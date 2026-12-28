#!/usr/bin/env python3
"""Presses the reader's buttons in the boot menu, in an emulator, and checks what starts, what is written and what is shown.

Build what run.py needs, and the menu app once more for the reader with the third kind of panel:

    idf.py -C menu -B menu/build/x4c -DISW_BOARD=$PWD/tests/emulator/x4c.h build

Then: tests/emulator/keys.py --qemu <path to qemu-system-xtensa of eink-qemu>

The pictures are compared with menu.png and moved.png beside this file. --save writes them anew: look at them then.
"""
import argparse
import concurrent.futures
import pathlib
import re
import socket
import struct
import subprocess
import sys
import tempfile
import time
import zlib

import run
from run import NOTHING, SOFTWARE, WAKE, three_starts

HERE = pathlib.Path(__file__).parent
run.BUILT["menu for x4c"] = run.ROOT / "menu/build/x4c/inkswitch_menu.bin"


def identity(name, version, app):
    """As the installer records it. An image carries its SHA-256 at its end."""
    return name.encode().ljust(32, b"\0") + version.encode().ljust(32, b"\0") + (
        run.BUILT[app].read_bytes()[-32:] if app else bytes(32))


def record(chosen, first, second):
    body = b"ISWR" + struct.pack("<HHIBBBBII", 1, 220, 1, chosen, 0, 0, 0, 0, 0) + identity(*first) + identity(*second)
    return body + struct.pack("<I", zlib.crc32(body))


ONE, TWO = ("First firmware", "2.1.0", "one"), ("Second firmware", "0.3.1", "two")
BOTH = ("one", "two")


def described(app):
    """The version in the image's app description."""
    return run.BUILT[app].read_bytes()[48:80].split(b"\0")[0].decode()


# name: machine, slot of otadata, images, damaged, record, steps, what is written, and the choice in the record.
# A step is a line to wait for, a key in brackets, or a picture in angle brackets.
CASES = {
    "choose the second": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1"] + three_starts("two", "app1", record="*"),
        ("otadata", "iswrec"), 1),
    "choose the first": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[up]", "menu: at 0", "[power]", "menu: start app0"] + three_starts("one", "app0", record="*"),
        ("otadata", "iswrec"), 0),
    "choose the one used last": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1"] + three_starts("two", "app1", record="*"), (), 1),
    "choose without a record": (
        "x4pro", None, BOTH, (), b"",
        [f"menu: {NOTHING}", "menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1", f"loader {SOFTWARE}"],
        ("otadata", "iswrec"), 1),
    "walk away after a key": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "menu: start app0"], (), 0),
    "choose a damaged one": (
        "x4pro", 0, BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", "menu: app1 cannot start", "menu: at 0", "menu: start app0"], (), 0),
    "one firmware": (
        "x4pro", 0, ("one", None), (), record(0, ONE, ("", "", None)),
        ["menu: ready", "[down]", "menu: at 0", "[power]", "menu: start app0"], (), 0),
    "Power is stuck": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: shown", "[+power]", "menu: ready", "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    "nothing to start, and Power wakes the reader": (
        "x4pro", None, (None, None), (), b"",
        [f"menu: {NOTHING}", "menu: ready", "menu: sleep", "[power]", f"loader {WAKE}", "menu: ready"], (), None),
    "a new image, with a version": (
        "x4pro", 1, BOTH, (), record(0, ONE, ("Second firmware", "old", "one")),
        [f'menu: app1 is "First firmware" "{described("two")}"', "menu: ready", "menu: start app1"], ("iswrec",), 1),
    "a new image, without a version": (
        "x4pro", 0, BOTH, (), record(0, ("CrossPoint", "2.1.0", "one"), ("Second firmware", "old", None)),
        ['menu: app1 is "CrossPoint" ""', "menu: ready", "menu: start app0"], ("iswrec",), 0),
    "the panel is a UC8279": ("x4pro,panel=uc8279-68", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel UC8279", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
    "the panel is a UC8179": ("x4pro,panel=uc8179", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel UC8179", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
    "the panel is an SSD1677": ("x4c,panel=ssd1677", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel SSD1677", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
}


def read_ppm(path):
    """Width, height, and one byte for each pixel: 1 is dark."""
    data = path.read_bytes()
    m = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    if not m:
        return None
    width, height = int(m[1]), int(m[2])
    green = data[m.end() + 1::3]
    return (width, height, bytes(g < 128 for g in green)) if len(green) == width * height else None


def png(picture):
    width, height, dark = picture

    def part(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    rows = b"".join(b"\0" + bytes(sum((1 - dark[y * width + x + i]) << 7 - i for i in range(8)) for x in range(0, width, 8))
                    for y in range(height))
    return (b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 1, 0, 0, 0, 0)) +
            part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b""))


class Emulator:
    def __init__(self, qemu, folder, name, machine, content, extra=(), icount="shift=0,sleep=off"):
        self.base = folder / re.sub(r"\W+", "-", name)
        self.keys = f"/machine/{machine.split(',')[0]}-keys"
        self.flash, self.log = self.base.with_suffix(".bin"), self.base.with_suffix(".log")
        self.flash.write_bytes(content)
        self.log.touch()
        ours, theirs = socket.socketpair()
        self.monitor = ours
        self.monitor.settimeout(20)
        self.process = subprocess.Popen(
            [qemu, "-machine", machine, "-display", "none", "-nic", "none", "-icount", icount, *extra,
             "-drive", f"file={self.flash},if=mtd,format=raw", "-chardev", f"file,id=log,path={self.log}",
             "-serial", "chardev:log", "-chardev", f"socket,id=mon,fd={theirs.fileno()}", "-mon", "chardev=mon"],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, pass_fds=[theirs.fileno()])
        theirs.close()
        self.answer()

    def answer(self):
        got = b""
        while not got.endswith(b"(qemu) "):
            some = self.monitor.recv(65536)
            if not some:
                raise OSError("the emulator is gone")
            got += some

    def ask(self, line):
        self.monitor.sendall(line.encode() + b"\n")
        self.answer()

    def press(self, key):
        time.sleep(0.15)  # until the last key is up for the menu too. The reader's clock runs several times as fast
        self.ask(f"qom-set {self.keys} {key} true")
        time.sleep(0.1)
        self.ask(f"qom-set {self.keys} {key} false")

    def picture(self):
        path = self.base.with_suffix(".ppm")
        self.ask(f"screendump {path} panel")
        for _ in range(50):
            if path.exists() and (got := read_ppm(path)):
                return got
            time.sleep(0.05)
        return None

    def said(self):
        return run.said(self.log.read_text(errors="replace"))

    def end(self):
        self.process.kill()
        self.process.wait()
        self.monitor.close()


def follow(emulator, steps, limit, save):
    """The first thing that is not as the steps say, or None."""
    seen, began = 0, time.monotonic()
    for step in steps:
        if step.startswith("[+"):  # and never up again
            emulator.ask(f"qom-set {emulator.keys} {step.strip('[+]')} true")
        elif step.startswith("["):
            emulator.press(step.strip("[]"))
        elif step.startswith("<"):
            name = step.strip("<>")
            picture = emulator.picture()
            if not picture or not any(picture[2]):
                return f"the screen is empty, and not {name}.png"
            if save:
                (HERE / f"{name}.png").write_bytes(png(picture))
            elif png(picture) != (HERE / f"{name}.png").read_bytes():
                emulator.base.with_suffix(f".{name}.png").write_bytes(png(picture))
                return f"the screen is not {name}.png"
        else:
            while True:
                lines = emulator.said()
                found = [i for i in range(seen, len(lines)) if re.match(re.escape(step).replace(r"\*", ".*"), lines[i])]
                if found:
                    seen = found[0] + 1
                    break
                if emulator.process.poll() is not None or time.monotonic() - began > limit:
                    return f"never said: {step}"
                time.sleep(0.05)
    return None


def run_case(qemu, folder, name, limit, save):
    machine, slot, slots, damaged, kept, steps, written, chosen = CASES[name]
    menu = run.BUILT["menu"]
    if machine.startswith("x4c"):
        menu = run.BUILT["menu for x4c"]
    content = run.image(slot, slots, damaged, (kept,), menu=menu)
    began, wrong, emulator = time.monotonic(), None, None
    try:
        emulator = Emulator(qemu, folder, name, machine, content)
        wrong = follow(emulator, steps, limit, save)
    except OSError as problem:
        wrong = str(problem)
    finally:
        if emulator:
            emulator.end()
    after, log = emulator.flash.read_bytes(), emulator.log.read_text(errors="replace")
    changed = {part for part, (at, size) in {"loader": (0, 0x8000), "table": (0x8000, 0x1000), **run.offsets()}.items()
                           if content[at:at + size] != after[at:at + size]}
    if not wrong and changed != set(written):
        wrong = f"written: {sorted(changed)}, and not {sorted(written)}"
    if not wrong and chosen is not None:
        wrong = wrong_choice(after, chosen, bool(kept) or "iswrec" in written)
    return name, wrong, log, time.monotonic() - began


def wrong_choice(flash, chosen, recorded):
    """Reads the record and otadata by itself, with none of the code that wrote them."""
    at = run.offsets()
    best = None
    for i in range(2):
        r = flash[at["iswrec"][0] + i * 0x1000:][:220]
        if r[:4] == b"ISWR" and struct.unpack("<I", r[216:])[0] == zlib.crc32(r[:216]):
            sequence = struct.unpack("<I", r[8:12])[0]
            best = max(best or (0, 0), (sequence, r[12]))
    entries = []
    for i in range(2):
        e = flash[at["otadata"][0] + i * 0x1000:][:32]
        if e[:4] != b"\xff" * 4 and struct.unpack("<I", e[28:])[0] == zlib.crc32(e[:4], 0xFFFFFFFF):
            entries.append(struct.unpack("<I", e[:4])[0])
    named = (max(entries) - 1) % 2 if entries else None
    if named != chosen:
        return f"otadata names {named}, and not {chosen}"
    if recorded and best is None:
        return "no valid record"
    return None


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=60, help="seconds for each case")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--save", action="store_true", help="keep the pictures as the right ones")
    args.add_argument("--logs", type=pathlib.Path, help="a folder to keep the logs in")
    args = args.parse_args()
    if missing := [str(p.relative_to(run.ROOT)) for p in run.BUILT.values() if not p.exists()]:
        sys.exit(f"Not built yet: {', '.join(missing)}. See --help.")
    names, bad = [n for n in CASES if args.only in n], 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
        for job in [pool.submit(run_case, args.qemu, pathlib.Path(folder), n, args.limit, args.save) for n in names]:
            name, wrong, log, seconds = job.result()
            print(f"{'FAIL' if wrong else 'ok  '} {name} ({seconds:.0f} s){': ' + wrong if wrong else ''}")
            if args.logs:
                args.logs.mkdir(parents=True, exist_ok=True)
                (args.logs / (re.sub(r"\W+", "-", name) + ".log")).write_text(log)
            if wrong:
                bad += 1
                print(*["    " + line for line in run.said(log)[-14:]], sep="\n")
    print(f"keys: {len(names) - bad} of {len(names)} cases as expected")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
