#!/usr/bin/env python3
"""Reads a book in a released firmware under inkswitch's loader, in an emulator: sleeps, wakes, and resets.

Build first what run.py says. Fetch the release with a tool of your own. Nothing here downloads anything:

    curl -LO https://github.com/crosspoint-reader/crosspoint-reader/releases/download/2.1.0/crosspoint-2.1.0-x4pro.bin

Then: tests/emulator/released.py --qemu <path to qemu-system-xtensa of eink-qemu> --firmware <that file>

Another file than this release is not started. Without a file it says "not run", which is no pass. The firmware is a
project of its own, and nothing of it is kept in this repository. The book is made here, with the page's number on it.
"""
import argparse
import concurrent.futures
import hashlib
import pathlib
import sys
import tempfile
import time

import book
import card
import flash
from emulator import FAILED, TICKS, WithClock, file_name, keep_log, png

NAME, VERSION = "CrossPoint", "2.1.0"
SHA256 = "e815cb538285c64ec8c532bcb5b91fd327cfb2f83ae3174f2802fe005199b771"
# Where its screens have what is needed, in pixels.
BROWSE, FIRST_FILE = "240,353", "240,147"
ROWS = "240,195", "240,325"  # of the menu
# Seconds that a key is down, on the reader's own clock.
PRESS, LONG = 0.15, 1
WAKE, BY_HAND = "loader 5, wake", "loader 1, by hand"


def dark(picture, left, top, right, bottom):
    """How much of a part of a picture is dark, from 0 to 1."""
    width, _, dots = picture
    rows = [dots[y * width + left:y * width + right] for y in range(top, bottom)]
    return sum(map(sum, rows)) / ((right - left) * (bottom - top))


# How to know a screen. A change alone is not enough: "booting" and "indexing" come in between.
SCREENS = {
    "home": lambda p: 0.03 < dark(p, 60, 150, 250, 185) < 0.4 and dark(p, 180, 440, 300, 480) < 0.4,
    "files": lambda p: max(dark(p, 20, y, 460, y + 1) for y in range(80, 110)) > 0.9 and dark(p, 180, 150, 300, 190) < 0.5,
    "page": lambda p: 0.02 < dark(p, 20, 20, 170, 50) < 0.4 and 0.02 < dark(p, 200, 775, 290, 800) < 0.4,
    # The panel is all black for a moment before the logo comes.
    "asleep": lambda p: dark(p, 0, 0, 480, 300) == 1 and 0.2 < dark(p, 185, 340, 295, 470) < 0.9,
}


class Fault(Exception):
    pass


class Reader(WithClock):
    """An emulated reader with a card, and what a hand and an eye do with it."""

    def __init__(self, qemu, folder, name, content):
        image = folder / f"{file_name(name)}.img"
        image.write_bytes(card.image({"numbers.epub": book.book("Numbers", 9)}))
        super().__init__(qemu, folder, name, "x4pro", content,
                         extra=["-drive", f"file={image},if=sd,format=raw"])
        self.pictures = []

    def until(self, what, true, limit=40, pause=0.1):
        """`limit` and `pause` count on the reader's clock. It may stand still or be slow, so there is an end on ours, too."""
        began, passed = time.monotonic(), 0
        while not true():
            if passed > limit or time.monotonic() - began > 5 * limit:
                raise Fault(f"never came: {what}")
            passed += self.wait(pause)

    def screen(self, kind, not_this=None, limit=40):
        """Waits for this kind of screen, until it stays the same for half a second. Gives its picture."""
        seen = [None]

        def there():
            last, seen[0] = seen[0], self.picture()
            return seen[0] and SCREENS[kind](seen[0]) and seen[0] != not_this and seen[0] == last

        try:
            self.until(kind, there, limit, 0.5)
        finally:
            self.pictures.append((kind, seen[0]))
        return seen[0]

    def starts(self):
        return [line for line in self.said() if line.startswith("loader ")]

    def menus(self):
        return self.said().count("inkswitch boot menu")

    def tap_row(self):
        self.finger(ROWS[self.slot])
        self.finger("up")

    def open_book(self, turns, by_tap=False):
        """From the menu to a page after the first. Gives its picture."""
        self.until("the menu", lambda: "menu: ready" in self.said())
        self.menu = self.picture()
        self.tap_row() if by_tap else self.hold("power", LONG)
        self.until("the start of the firmware", lambda: len(self.starts()) == 2)
        # The menu's last picture stands until the firmware draws, and with the second row marked it looks like a home.
        self.screen("home", not_this=self.picture())
        self.ask(f"qom-set /machine/gt911 tap {BROWSE}")
        self.screen("files")
        self.ask(f"qom-set /machine/gt911 tap {FIRST_FILE}")
        shown = self.screen("page")
        for _ in range(turns):
            self.hold("down", PRESS)
            shown = self.screen("page", not_this=shown)
        return shown

    def sleep(self):
        self.hold("power", LONG)
        self.screen("asleep")
        # The picture stands before the chip sleeps. After that the clock may stand still.
        self.wait(2)

    def reset(self):
        """Resets it, and waits for the menu, which has to look as it did over an empty panel."""
        count, left = self.menus(), self.picture()
        self.ask("system_reset")
        self.until("the start after a reset", lambda: self.menus() == count + 1, pause=0.01)
        if self.picture() != left or left == self.menu:
            raise Fault("the menu had not the firmware's picture before it")
        self.until("the menu after a reset", lambda: self.menus() == count + 1 and self.said()[-1] == "menu: ready")
        self.pictures.append(("menu", self.picture()))
        if self.pictures[-1][1] != self.menu:
            raise Fault("the menu looks different over the firmware's picture")


def sleeps(reader):
    """Sleeps and wakes four times on one page, each soon after the start before. Three crashes like that open the menu."""
    page = reader.open_book(3)
    before = len(reader.starts())
    for number in range(1, 5):
        began = reader.ticks()
        reader.sleep()
        if (took := (reader.ticks() - began) / TICKS) > 50:
            raise Fault(f"sleep {number} came only after {took:.0f} seconds, and proves nothing about the crash rule")
        reader.hold("power", LONG)
        reader.until(f"start {number} after a sleep", lambda: len(reader.starts()) == before + number)
        if reader.screen("page") != page:
            raise Fault(f"wake {number} shows another page")
    if reader.starts()[before:] != [WAKE] * 4:
        raise Fault(f"the starts were {reader.starts()[before:]}")
    if reader.menus() != 1:
        raise Fault("the menu opened after a wake")


def reset_while_reading(reader):
    reader.open_book(1)
    reader.reset()


def reset_while_asleep(reader):
    reader.open_book(1)
    reader.sleep()
    reader.reset()


def tap_in_the_menu(reader):
    """The menu and the firmware use one touch chip, one after the other. Here in both orders, with a sleep in between."""
    reader.open_book(1, by_tap=True)
    reader.sleep()
    reader.reset()
    count = len(reader.starts())
    reader.tap_row()
    reader.until("the start after a second tap", lambda: len(reader.starts()) == count + 1)
    if sum(line.startswith("menu: tap at") for line in reader.said()) != 2 or "menu: no touch chip answers" in reader.said():
        raise Fault("the menu did not see both taps")


COURSES = {
    "sleep and wake, four times on one page": sleeps,
    "a reset while reading opens the menu": reset_while_reading,
    "a reset while asleep opens the menu": reset_while_asleep,
    "a tap in the menu starts it, and its own taps work": tap_in_the_menu,
}


def content_with(slot):
    """The released firmware in this slot, chosen, and the test app in the other one."""
    apps = {slot: "released", 1 - slot: "one"}
    names = {"released": (NAME, VERSION, "released"), "one": ("Test app", "1", "one")}
    return flash.image(slot, (apps[0], apps[1]), (), (flash.record(slot, names[apps[0]], names[apps[1]]),), orders="")


def run(qemu, folder, name, slot, keep):
    course, name = COURSES[name], f"{name}, from slot {slot}"
    content = content_with(slot)
    reader, fault = Reader(qemu, folder, name, content), None
    reader.slot = slot
    try:
        course(reader)
    except (Fault, OSError) as e:
        fault = str(e)
    finally:
        reader.end()
    changed = flash.changed(content, reader.flash.read_bytes())
    if touched := set(changed) & {"loader", "table", "otadata", "menu", "iswrec", "app0", "app1"}:
        fault = fault or f"{', '.join(sorted(touched))} changed"
    kept = keep_log(keep or FAILED, f"released {name}", reader.text()) if keep or fault else None
    if keep:
        for i, (what, picture) in enumerate(reader.pictures):
            (keep / f"{file_name(name)}-{i:02}-{file_name(what)}.png").write_bytes(png(picture))
    return name, reader.why(fault), changed, reader.said(), kept


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--firmware", type=pathlib.Path, help=f"{NAME} {VERSION} for the X4 Pro, as released")
    args.add_argument("--only", default="", help="courses with this text in their name")
    args.add_argument("--keep", type=pathlib.Path, help="a folder for all logs and the pictures, outside the repository")
    args = args.parse_args()
    if not args.firmware or not args.firmware.exists():
        print(f"not run: this needs the file of {NAME} {VERSION}. The head of this script says where it is.")
        return
    if hashlib.sha256(args.firmware.read_bytes()).hexdigest() != SHA256:
        sys.exit(f"This is not {NAME} {VERSION} as it was tried here, and is not started.")
    flash.need("loader", "menu", "one")
    flash.BUILT["released"] = args.firmware
    bad = 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(2 * len(COURSES)) as pool:
        jobs = [pool.submit(run, args.qemu, pathlib.Path(folder), name, slot, args.keep)
                for slot in (0, 1) for name in COURSES if args.only in f"{name}, from slot {slot}"]
        for name, fault, changed, said, kept in (job.result() for job in jobs):
            print(f"{'FAIL' if fault else 'ok  '} {name}. Changed in the flash: {', '.join(changed) or 'nothing'}")
            if fault:
                bad += 1
                print(f"    {fault}\n    its log: {kept}\n    " + "\n    ".join(said[-8:]))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
