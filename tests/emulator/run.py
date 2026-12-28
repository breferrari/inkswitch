#!/usr/bin/env python3
"""Starts whole flash images in an emulator and compares what the loader and the apps say with what is expected.

Build first, in an ESP-IDF v5.5.5 shell, from the root of the repository:

    idf.py -C bootloader build
    idf.py -C menu build
    idf.py -C tests/emulator/app -B tests/emulator/app/build/one -DISW_APP_NAME=one build
    idf.py -C tests/emulator/app -B tests/emulator/app/build/two -DISW_APP_NAME=two build

Then: tests/emulator/run.py --qemu <path to qemu-system-xtensa of eink-qemu>

It uses no reader and no network. docs/proofs/p6-emulator.md says which emulator, and what this can and cannot show.
"""
import argparse
import concurrent.futures
import csv
import hashlib
import pathlib
import re
import struct
import subprocess
import sys
import tempfile
import time
import zlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
FLASH_BYTES = 16 * 1024 * 1024
TABLE = ROOT / "profiles/xteink-x4-pro.partitions.csv"
BUILT = {
    "loader": ROOT / "bootloader/build/bootloader/bootloader.bin",
    "table": ROOT / "bootloader/build/partition_table/partition-table.bin",
    "menu": ROOT / "menu/build/inkswitch_menu.bin",
    "one": ROOT / "tests/emulator/app/build/one/isw_test_one.bin",
    "two": ROOT / "tests/emulator/app/build/two/isw_test_two.bin",
}

# What the chip answers, from ESP-IDF's soc/reset_reasons.h, and what an app is told, from esp_system.h and esp_sleep.h.
# 12 is a software reset of the CPU, which is how esp_restart() does it on this chip.
POWER_ON, SOFTWARE, WAKE = "1, by hand", "12, restart", "5, wake"
APP_POWER_ON, APP_SOFTWARE, APP_WAKE = "reason=1 wake=0", "reason=3 wake=0", "reason=8 wake=4"


NO_RECORD = "record found 0"
UNREADABLE = "record cannot be read"


def three_starts(name, partition, first=(SOFTWARE, APP_SOFTWARE), record=NO_RECORD):
    """An app starts, restarts itself, sleeps, and wakes. The loader runs before each, and no menu comes between."""
    app = f"test app: name=isw_test_{name} partition={partition}"
    return [
        f"loader {first[0]}", f"loader {record}", f"{app} start=1 {first[1]}",
        f"loader {SOFTWARE}", f"loader {record}", f"{app} start=2 {APP_SOFTWARE}",
        f"loader {WAKE}", f"loader {record}", f"{app} start=3 {APP_WAKE}",
        "test app: done",
    ]


def menu(then, record=NO_RECORD, reset=POWER_ON):
    """The menu app opens, reads the same record as the loader, and goes on by itself after its wait."""
    return [f"loader {reset}", f"loader {record}", "inkswitch boot menu", f"menu {record}", f"menu: {then}"]


NOTHING = "nothing to start"
# Ends a case early. An image that is tried and does not start overwrites the memory in which the test app counts.
MORE = "and so on"
AT_ONCE = (POWER_ON, APP_POWER_ON)


# One record for every reader of the format, and the same one as a later version would write it: longer, with a right CRC.
RECORD = (ROOT / "common/testdata/record-v1.bin").read_bytes()
LATER = RECORD[:4] + struct.pack("<HH", 2, 300) + RECORD[8:216] + bytes(80)
LATER += struct.pack("<I", zlib.crc32(LATER))

# name: the slot that otadata names, the image in each slot, what is damaged, what has to be said,
# and then, if anything, what is in the two sectors of the record, and the partitions that the table does not have
CASES = {
    "a power-on opens the menu, a wake does not, slot 0": (
        0, ("one", "two"), (), menu("start app0") + three_starts("one", "app0")),
    "a power-on opens the menu, a wake does not, slot 1": (
        1, ("one", "two"), (), menu("start app1") + three_starts("two", "app1")),
    "otadata is empty": (None, ("one", "two"), (), menu(NOTHING)),
    "a record": (None, ("one", "two"), (), menu(NOTHING, "record found 2, sector 1, chosen 1"), (b"", RECORD)),
    "a record beside a later version": (
        None, ("one", "two"), (), menu(NOTHING, "record found 3, sector 0, chosen 1"), (RECORD, LATER)),
    "only a later version": (None, ("one", "two"), (), menu(NOTHING, "record found 1"), (LATER, b"")),
    "the chosen slot is empty": (1, ("one", None), (), menu(NOTHING)),
    "the chosen slot is damaged": (
        1, ("one", "two"), ("app1",), menu("start app1") + menu("app1 does not start", reset=SOFTWARE)),
    "the menu app is damaged": (1, ("one", "two"), ("menu",), three_starts("two", "app1", AT_ONCE)),
    "the menu app and the chosen slot are damaged": (
        1, ("one", "two"), ("menu", "app1"), three_starts("one", "app0", AT_ONCE)[:3] + [MORE]),
    "no menu app, as while inkswitch is removed": (
        1, ("one", "two"), (), three_starts("two", "app1", AT_ONCE, UNREADABLE), (), ("menu", "iswrec")),
    "no menu app and an empty otadata": (
        None, ("one", "two"), (), three_starts("one", "app0", AT_ONCE, UNREADABLE), (), ("menu", "iswrec")),
}


def offsets():
    rows = csv.reader(line for line in TABLE.read_text().splitlines() if line and not line.startswith("#"))
    return {row[0].strip(): (int(row[3], 0), int(row[4], 0)) for row in rows}


def otadata(slot):
    """One valid entry. ESP-IDF starts slot (sequence - 1) modulo the number of slots."""
    if slot is None:
        return b""
    sequence = struct.pack("<I", slot + 1)
    return sequence + b"\xff" * 24 + struct.pack("<I", zlib.crc32(sequence, 0xFFFFFFFF))


def table_without(gone):
    """The table that was built, without some partitions, and with the right MD5 behind it."""
    built = BUILT["table"].read_bytes()
    entries = [built[i:i + 32] for i in range(0, len(built), 32) if built[i:i + 2] == b"\xaa\x50"]
    kept = b"".join(e for e in entries if e[12:28].rstrip(b"\0").decode() not in gone)
    return kept + b"\xeb\xeb" + b"\xff" * 14 + hashlib.md5(kept).digest()


def image(slot, slots, damaged, record=(), gone=(), menu=None):
    flash, at = bytearray(b"\xff" * FLASH_BYTES), offsets()

    def put(offset, size, data):
        if len(data) > size:
            sys.exit(f"{len(data)} bytes do not fit into {size} at {offset:#x}")
        flash[offset:offset + len(data)] = data

    put(0x0, 0x8000, BUILT["loader"].read_bytes())
    put(0x8000, 0x1000, table_without(gone))
    put(*at["otadata"], otadata(slot))
    put(*at["menu"], (menu or BUILT["menu"]).read_bytes())
    for i, app in enumerate(slots):
        if app:
            put(*at[f"app{i}"], BUILT[app].read_bytes())
    for i, sector in enumerate(record):
        put(at["iswrec"][0] + i * 0x1000, 0x1000, sector)
    for part in damaged:
        flash[at[part][0] + 0x10000] ^= 0x01
    return bytes(flash)


def said(log):
    """The lines that count, in order, with the loader's shortened."""
    found = []
    for line in log.splitlines():
        if m := re.search(r"inkswitch loader: reset reason (\d+, (?:by hand|restart|wake))", line):
            found.append(f"loader {m[1]}")
        elif m := re.search(r"(inkswitch|menu) (record): (found .*|cannot be read)", line):
            found.append(f"{'loader' if m[1] == 'inkswitch' else 'menu'} {m[2]} {m[3].strip()}")
        elif m := re.search(r"test app: .*|inkswitch boot menu|menu: .*", line):
            found.append(m[0].strip())
    return found


def starts(log):
    """What starts, without what the menu app says beside it."""
    return [line for line in said(log) if not re.match(r"menu: (app\d is|panel|shown|ready|at) ?", line)]


def start(qemu, folder, name, case, limit):
    slot, slots, damaged, expected, *more = case
    content = image(slot, slots, damaged, *more)
    file = re.sub(r"\W+", "-", name)
    flash, log = folder / f"{file}.bin", folder / f"{file}.log"
    flash.write_bytes(content)
    log.touch()
    emulator = subprocess.Popen(
        [qemu, "-machine", "x4pro", "-display", "none", "-monitor", "none", "-nic", "none",
         "-icount", "shift=0,sleep=off", "-drive", f"file={flash},if=mtd,format=raw",
         "-chardev", f"file,id=log,path={log}", "-serial", "chardev:log"],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    more = expected[-1] == MORE
    expected = expected[:-1] if more else expected
    began, ended = time.monotonic(), None
    try:
        # Look on for a moment after the last expected line, so that one start too many is seen.
        while time.monotonic() - began < limit and emulator.poll() is None:
            if ended is None and len(starts(log.read_text(errors="replace"))) >= len(expected):
                ended = time.monotonic()
            if ended and time.monotonic() - ended > 2:
                break
            time.sleep(0.1)
        died = emulator.poll()
    finally:
        emulator.kill()
        output = emulator.communicate()[0].decode(errors="replace")
    before, after = content, flash.read_bytes()
    written = [part for part, (at, size) in {"loader": (0, 0x8000), "table": (0x8000, 0x1000), **offsets()}.items()
               if before[at:at + size] != after[at:at + size]]
    text = log.read_text(errors="replace")
    if died is not None:
        text += f"\nThe emulator ended by itself, exit {died}: {output}"
    got = starts(text)[:len(expected)] if more else starts(text)
    return name, got == expected and died is None, expected, got, text, time.monotonic() - began, written


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=45, help="seconds for each case")
    args.add_argument("--logs", type=pathlib.Path, help="a folder to keep the images' logs in")
    args = args.parse_args()
    if missing := [str(p.relative_to(ROOT)) for p in BUILT.values() if not p.exists()]:
        sys.exit(f"Not built yet: {', '.join(missing)}. See --help.")

    bad = 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(3) as pool:
        runs = [pool.submit(start, args.qemu, pathlib.Path(folder), n, c, args.limit) for n, c in CASES.items()]
        for run in runs:
            name, ok, expected, got, text, seconds, written = run.result()
            print(f"{'ok  ' if ok else 'FAIL'} {name} ({seconds:.0f} s). Written to the flash: {', '.join(written) or 'nothing'}")
            if args.logs:
                args.logs.mkdir(parents=True, exist_ok=True)
                (args.logs / f"{name}.log".replace(" ", "-")).write_text(text)
            if not ok:
                bad += 1
                print("  expected:", *expected, sep="\n    ")
                print("  got:", *(got or ["nothing"]), sep="\n    ")
                print("  end of the log:", *text.splitlines()[-15:], sep="\n    ")
    print(f"emulator: {len(CASES) - bad} of {len(CASES)} cases as expected")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
