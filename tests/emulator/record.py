#!/usr/bin/env python3
"""Records the boot menu with two released firmwares, in an emulator, as docs/boot-menu.gif.

    tests/emulator/record.py --qemu <file> --card <image of a card> --out docs/boot-menu.gif \\
        --first "CrossPoint" 2.1.0 crosspoint.bin --second "HA Paper" 0.3.1 ha-paper.bin

The firmwares are the app images that their projects release, unchanged. None is kept in this repository. eink-qemu has
mksd.py for the card. The names are written into the record here, as the installer will do it. Build as keys.py says.

The emulator is slower than a reader. So each picture is stamped with the reader's own clock, and the recording runs at
the speed that the emulated reader had. That is the emulator's idea of its speed, and not a measurement of a reader.
"""
import argparse
import pathlib
import socket
import subprocess
import sys
import tempfile
import threading
import time

import keys
import run

# The chip's RTC counter: this many ticks a second in the emulator.
TICKS = 136000


class Film:
    def __init__(self, emulator, folder):
        self.emulator, self.folder = emulator, folder
        self.frames, self.gone, self.before, self.running = [], 0, 0, True
        self.lock = threading.Lock()
        self.thread = threading.Thread(target=self.take)

    def clock(self):
        """Seconds the reader has run. A reset sets its counter to 0."""
        now = self.emulator.ticks()
        if now < self.before:
            self.gone += self.before
        self.before = now
        return (self.gone + now) / TICKS

    def take(self):
        while self.running:
            began = time.monotonic()
            path = self.folder / f"{len(self.frames):04}.png"
            with self.lock:
                at = self.clock()
                self.emulator.ask(f"screendump {path} -f png panel")
            self.frames.append((at, path))
            time.sleep(max(0, 0.15 - (time.monotonic() - began)))

    def rest(self, seconds):
        with self.lock:
            until = self.clock() + seconds
        while True:
            time.sleep(0.05)
            with self.lock:
                if self.clock() >= until:
                    return

    def press(self, key):
        with self.lock:
            self.emulator.ask(f"qom-set {self.emulator.keys} {key} true")
        self.rest(0.15)
        with self.lock:
            self.emulator.ask(f"qom-set {self.emulator.keys} {key} false")

    def reset(self):
        with self.lock:
            self.emulator.ask("system_reset")


class Reader(keys.Emulator):
    """With the chip's memory open to this script, to read its clock."""

    def ticks(self):
        # Bit 31 latches the counter.
        self.qtest("writel 0x6000800c 0x80000000")
        return self.qtest("readl 0x60008010") | self.qtest("readl 0x60008014") << 32

    def qtest(self, line):
        self.chip.write(line + "\n")
        self.chip.flush()
        answer = self.chip.readline().split()
        return int(answer[1], 16) if len(answer) > 1 else 0


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--card", type=pathlib.Path, required=True)
    args.add_argument("--first", nargs=3, required=True, metavar=("NAME", "VERSION", "FILE"))
    args.add_argument("--second", nargs=3, required=True, metavar=("NAME", "VERSION", "FILE"))
    args.add_argument("--out", type=pathlib.Path, required=True)
    args = args.parse_args()
    run.BUILT.update(first=pathlib.Path(args.first[2]), second=pathlib.Path(args.second[2]))
    kept = keys.record(0, (*args.first[:2], "first"), (*args.second[:2], "second"))
    content = run.image(0, ("first", "second"), (), (kept,))


    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        door = folder / "q"
        reader = Reader(args.qemu, folder, "film", "x4pro", content, icount="shift=0,sleep=on", extra=[
            "-drive", f"file={args.card},if=sd,format=raw,snapshot=on",
            "-qtest", f"unix:{door},server=on,wait=off", "-qtest-log", "none"])
        try:
            line = socket.socket(socket.AF_UNIX)
            line.connect(str(door))
            reader.chip = line.makefile("rw")
            film = Film(reader, folder)

            def wait(text, count=1):
                began = time.monotonic()
                while reader.log.read_text(errors="replace").count(text) < count:
                    if time.monotonic() - began > 60:
                        sys.exit(f"never said: {text}\n" + "\n".join(reader.said()[-12:]))
                    time.sleep(0.03)

            wait("menu: ready")
            film.thread.start()
            film.rest(1.5)
            film.press("down")
            wait("menu: at 1")
            film.rest(0.7)
            film.press("power")
            wait("menu: start app1")
            film.rest(8)
            film.reset()
            wait("menu: ready", 2)
            film.rest(1.5)
            film.press("up")
            wait("menu: at 0")
            film.rest(0.7)
            film.press("power")
            wait("menu: start app0")
            film.rest(13)
            film.running = False
            film.thread.join()
        finally:
            reader.end()
        after = reader.flash.read_bytes()
        for part in ("app0", "app1"):
            at, size = run.offsets()[part]
            if content[at:at + size] != after[at:at + size]:
                sys.exit(f"{part} was changed")
        print(*reader.said(), sep="\n")
        # Only the pictures that differ from the one before.
        film.frames = [f for i, f in enumerate(film.frames)
                       if not i or f[1].read_bytes() != film.frames[i - 1][1].read_bytes()] + film.frames[-1:]
        times = [at for at, _ in film.frames]
        steps = [max(0.02, b - a) for a, b in zip(times, times[1:])] + [2.0]
        listing = "".join(f"file '{p}'\nduration {d:.3f}\n" for (_, p), d in zip(film.frames, steps))
        listing += f"file '{film.frames[-1][1]}'\n"  # or ffmpeg leaves out how long the last one stays
        (folder / "list.txt").write_text(listing)
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", folder / "list.txt", "-vf",
                        "scale=360:-1:flags=area,split[a][b];[a]palettegen=max_colors=16[p];[b][p]paletteuse=dither=none",
                        "-fps_mode", "vfr", args.out], check=True)
    print(f"{args.out}: {len(film.frames)} pictures, {times[-1] - times[0]:.0f} s, {args.out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
