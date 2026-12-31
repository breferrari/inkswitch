#!/usr/bin/env python3
"""Lets a firmware update itself over another one in an emulator, and puts that one back from the card with the reader's keys.

Build first what run.py says, and the menu app that puts back, which no reader gets yet:

    mkdir -p menu/build/back
    idf.py -C menu -B menu/build/back -DISW_PUT_BACK=1 app
    idf.py -C menu -B menu/build/backhangs -DISW_PUT_BACK=1 -DISW_BOARD=$PWD/tests/emulator/hangs.h app

The second one has a panel that hangs while Left is held.

Then: tests/emulator/put_back.py --qemu <path to qemu-system-xtensa of eink-qemu>

It uses no reader and no network, and writes to files only. --pictures <folder> keeps the screens, to look at.
"""
import argparse
import concurrent.futures
import pathlib
import struct
import sys
import tempfile
import time

import card
import flash
import revisions
from back import Card, done
from emulator import FAILED, LIMIT, WithClock, ends, keep_log, png
from images import with_changes

MENU, HANGS = "menu that puts back", "menu that puts back, and hangs"
MINE, OTHER = "First firmware", "Second one"  # the one that updates itself, and the one that this overwrites
FILE = "inkswitch/second-one.bin"
RECORD = flash.offsets()["iswrec"][0]
SECTOR = 0x1000


def version(image, text):
    return with_changes(image, (48, text.encode().ljust(32, b"\0")))


class Job:
    def __init__(self, args, folder):
        self.args, self.folder, self.starts = args, folder, 0
        self.old, self.other = (flash.BUILT[app].read_bytes() for app in ("one", "two"))
        self.new = version(self.old, "9.0")
        self.file = version(self.other, "2.5")

    def updated(self, to, state=None, menu=MENU):
        """`MINE` ran in the slot that is not `to`, and has just written its update over `OTHER` into `to`."""
        slots, known = [self.old] * 2, [(MINE, "1.0", "one")] * 2
        slots[to], known[to] = self.new, (OTHER, "2.0", "two")
        named = to if state is None else (1 - to, state)
        return flash.image(named, slots, (), (flash.record(1 - to, *known),), menu=menu, orders="sleep done done")

    def play(self, name, content, steps, drive=(), pictures=False):
        """Goes through the steps: a line to wait for, a key in brackets, a tap in round ones, a picture in angle brackets, or after a "!" the
        beginning of a line that must not have come so far."""
        self.starts += 1
        # Not the fast clock: there the 30 seconds of the menu are one second here, and a key may come too late.
        emulator = WithClock(self.args.qemu, self.folder, name, flash.MACHINE, content, extra=drive)
        wrong, at = None, 0
        try:
            for step in steps:
                if step[:2] in ("[+", "[-"):
                    emulator.key(step[2:-1], step[1] == "+")
                elif step[0] == "[":
                    emulator.press(step[1:-1])
                elif step[0] == "(":
                    emulator.wait(0.3)
                    emulator.finger(step[1:-1])
                    emulator.wait(0.1)
                    emulator.finger("up")
                    emulator.wait(0.3)
                elif step[0] == "<":
                    if self.args.pictures and pictures:
                        time.sleep(0.5)
                        (self.args.pictures / f"{step[1:-1]}.png").write_bytes(png(emulator.picture()))
                elif step[0] == "!":
                    if any(line.startswith(step[1:]) for line in emulator.said()):
                        wrong = f"it said: {step[1:]}"
                else:
                    def found():
                        said = emulator.said()
                        return [i + 1 for i in range(at, len(said)) if said[i].startswith(step)]

                    if emulator.until(found, self.args.limit):
                        at = found()[0]
                    else:
                        wrong = f"it did not say: {step}"
                if wrong:
                    break
            wrong = emulator.why(wrong)
        finally:
            emulator.end()
        after = emulator.flash.read_bytes()
        emulator.flash.unlink()
        return wrong, emulator.said(), emulator.text(), after


def offered(slot):
    return f'menu: "{OTHER}" can be put back into app{slot}'


def to_the_question(slot):
    """The third row, with whichever key is nearer: down from the second slot, up from the first."""
    return ["menu: ready", "[up]" if slot else "[down]", "menu: at 2", "[power]", "menu: checked: 0", "menu: asked"]


def put_back(slot):
    return [offered(slot), *to_the_question(slot), "[power]", "menu: put back: 0", f"menu: app{slot} is whole", "menu: at "]


def record(content):
    """The record that counts: names, versions and hashes of the slots, and what is missing."""
    best = max(flash.records(content), key=lambda s: struct.unpack("<I", s[8:12])[0])
    text = lambda at: best[at:at + 32].rstrip(b"\0").decode()
    return [(text(at), text(at + 32), best[at + 64:at + 96]) for at in (24, 120)], best[15], text(216)


def is_back(job, content, slot, before):
    """What is wrong with the flash, if the firmware should be back in this slot."""
    at = flash.offsets()[f"app{slot}"][0]
    names, missing, displaced = record(content)
    if content[at:at + len(job.file)] != job.file:
        return "the slot is not the file"
    if other := [part for part in flash.changed(before, content) if part not in (f"app{slot}", "iswrec")]:
        return f"changed too: {other}"
    if names[slot] != (OTHER, "2.5", job.file[-32:]) or names[1 - slot] != (MINE, "9.0", job.new[-32:]):
        return f"the record says {names}"
    return f"the record says that {displaced} is missing" if missing or displaced else None


def whole_run(job, slot, kind):
    """The update, the way back, and a start of each firmware from the menu. Gives the flash at the opening and at the end."""
    name = f"into app{slot}, {kind}"
    own = Card(job.folder, name, card.image({FILE: job.file, "inkswitch/another.bin": b"none"}, kind, True))
    before = job.updated(1 - slot)
    pictures = slot == 0 and kind == "FAT32"
    wrong, _, log, opened = job.play(name + ", opened", before, [f'menu: "{OTHER}" was overwritten', offered(slot), "menu: ready"],
                                     own.drive)
    if wrong or [*flash.changed(before, opened)] != ["iswrec"]:
        return name, wrong or f"the opening changed {flash.changed(before, opened)}", log, None
    steps = ["menu: ready", "<1-offered>", "[up]" if slot else "[down]", "menu: at 2", "<2-marked>", "[power]", "menu: asked",
             "<3-asked>", "[power]", "menu: put back: 0", "menu: at ", "<5-back>"]
    wrong, said, log, after = job.play(name, opened, steps, own.drive, pictures)
    wrong = wrong or is_back(job, after, slot, opened) or (None if own.same() else "the card is not the same")
    own.path.unlink()
    if wrong:
        return name, wrong, log, None
    # Without the card: nothing is missing, so nobody looks for one. The two have the names of the test apps.
    for app, chosen, key in (("two", slot, True), ("one", 1 - slot, False)):
        steps = ["!menu: \"", "menu: ready"] + (["[down]", f"menu: at {chosen}"] if key else [])
        steps += ["[power]", f"menu: start app{chosen}", f"test app: name=isw_test_{app} partition=app{chosen} "]
        wrong, _, log, _ = job.play(f"{name}, start {app}", after, steps)
        if wrong:
            return name, f"{app}: {wrong}", log, None
    return name, None, log, (slot, opened, after, said)


def states(job, slot, opened, after, said):
    """The flash after each step, and in the middle of it: a name, the flash, and whether the firmware is back. The record is
    written to the first sector with the name, and to the second one when nothing is missing any more."""
    content, back = opened, False
    begin = flash.offsets()[f"app{slot}"][0]

    def step(name, make):
        nonlocal content
        yield f"{name}, cut", make(content, True), back
        content = make(content, False)

    def record_steps(sector, name):
        at = RECORD + sector * SECTOR
        new = after[at:at + SECTOR]
        length = len(new.rstrip(b"\xff"))  # with the hash behind the record, if it is there
        yield from step(f"{name}, erase", lambda c, half: done(c, at, new, ("erase", 0, SECTOR), half))
        yield f"{name}, erased", content, back
        yield from step(f"{name}, write", lambda c, half: done(c, at, new, ("write", 0, length), half))
        yield f"{name}, written", content, back

    for line in said:
        if line.startswith(("menu: erase ", "menu: write ")):
            what, offset, length = line.split()[1], int(line.split()[2]), int(line.split()[3])
            header = what == "write" and offset == 0
            yield from step(f"{what} {offset}", lambda c, half: done(c, begin, job.file, (what, offset, length), half))
            back = header
            yield f"{what} {offset}, done", content, back
        elif line.startswith("menu: record: name"):
            yield from record_steps(0, "the name")
        elif line == f"menu: app{slot} is whole, and nothing is missing":
            yield from record_steps(1, "nothing is missing")
    assert content == after, flash.changed(content, after)


def cut(job, shared, slot, opened, name, content, back):
    name = f"into app{slot}, {name}"
    if back:
        # The record is put right, and the slot is not written once more.
        steps = [f'menu: app{slot} is "{OTHER}" "2.5"', "menu: ready", '!menu: "']
        wrong, _, log, after = job.play(name, content, steps, shared.drive)
        wrong = wrong or is_back(job, after, slot, opened)
        if not wrong and set(flash.changed(content, after)) - {"iswrec"}:
            wrong = "the slot was written again"
        return name, wrong, log
    wrong, _, log, after = job.play(name, content, put_back(slot), shared.drive)
    return name, wrong or is_back(job, after, slot, opened), log


def others(job):
    """Where nothing may be written: a name, the files on the card or None, the flash, the steps, and what else changes."""
    good, before = {FILE: job.file}, job.updated(1)
    at_question = [offered(0), *to_the_question(0)]
    broken = bytearray(job.file)
    broken[100000] ^= 1
    refused = [offered(0), "menu: ready", "[down]", "menu: at 2", "[power]"]
    missing = [f'menu: "{OTHER}" was overwritten', 'menu: its file is not on the card: "second-one.bin"', "menu: ready", "<6-missing>",
               "[down]", "menu: at 0"]
    unfit = ['menu: its file is no firmware for this slot: "second-one.bin"', "menu: ready", "<7-unfit>", "[down]", "menu: at 0"]
    yield "no card", None, before, missing
    yield "no file of this name", {"inkswitch/second one.bin": job.file}, before, missing
    yield "the answer is no", good, before, at_question + ["[down]", "menu: at 1", "!menu: erase"]
    # Writing over a slot is for the buttons alone, and under the question the rows are not on the screen.
    yield "a tap on the third row", good, before, [
        offered(0), "menu: ready", "(240,434)", "menu: tap at 240,434", "!menu: asked", "!menu: at", "!menu: start"]
    yield "taps at the question", good, before, at_question + [
        "(240,195)", "(240,325)", "(240,434)", "!menu: tap", "!menu: start", "!menu: erase", "[down]", "menu: at 1", "!menu: tap",
        "(240,325)", "menu: tap at 240,325", "menu: start app1"]
    # Nobody saw the question, so it is not asked. The panel hangs at it, or at the picture before it.
    yield "the panel hangs at the question", good, job.updated(1, menu=HANGS), [
        offered(0), "menu: ready", "[down]", "menu: at 2", "[power]", "[+up]", "menu: the panel hangs", "menu: at 1", "[-up]",
        "!menu: asked", "!menu: erase"]
    yield "the file is damaged", {FILE: bytes(broken)}, before, refused + ["menu: checked: 2", "menu: at 1", "<8-damaged>", "!menu: asked"]
    yield "the file is cut short", {FILE: job.file[:-1000]}, before, unfit
    # The header's lowest revision of the chip, times 100.
    later = with_changes(job.file, (15, struct.pack("<H", 9900)))
    yield "for a later revision of the chip", {FILE: later}, before, refused + ["menu: checked: 0", "menu: at 1", "!menu: asked"]
    # In the app description, which is behind two headers: the lowest revision of the fuses, times 100.
    fuses = with_changes(job.file, (32 + 176, struct.pack("<H", 9900)))
    yield "for a later revision of the chip's fuses", {FILE: fuses}, before, refused + ["menu: checked: 0", "menu: at 1", "!menu: asked"]
    yield "for another chip", {FILE: with_changes(job.file, (12, b"\x05\0"))}, before, unfit
    yield "no firmware", {FILE: b"text" * 5000}, before, unfit
    # What the question says of the file. The hash of what was overwritten is known since the opening.
    leave = ["[up]", "menu: at 1", "!menu: erase"]
    asked = lambda copy: [*at_question[:-1], f"menu: the copy is {copy}", "menu: asked"]
    yield "the file that was overwritten", {FILE: job.other}, before, asked("the same") + ["<9-same>", *leave]
    yield "another version of it", good, before, asked("another one") + leave
    unnamed = bytearray(job.other[:-32])
    unnamed[23] = 0  # the header says that no hash follows
    yield "a file without a hash", {FILE: bytes(unnamed)}, before, asked("not to compare") + ["<10-unknown>", *leave]
    # As a menu app from before the hash was kept left it.
    old = flash.image(1, [job.old, job.new], (), (flash.record(0, (MINE, "1.0", "one"), (MINE, "9.0", None), missing=OTHER),),
                      menu=MENU, orders="sleep done done")
    yield "a record without the hash", {FILE: job.other}, old, asked("not to compare") + leave
    yield "another firmware in its file", {FILE: job.old}, before, asked("another one") + ["<4-another>", "[up]", "menu: at 1", "!menu: erase"]
    # The loader would go back to the slot that the update left. An update is NEW until its first start.
    ready = ["menu: ready", '!menu: "Second one" can', "!menu: its file"]
    yield "the update was never started", good, job.updated(1, flash.NEW), ready
    yield "the update was started once", good, job.updated(1, flash.PENDING), ready


def on_a_chip(job, name, case):
    """The cases of revisions.txt: the menu asks if the loader would start the file, and writes nothing if not."""
    file = revisions.image(job.file, case)
    before = job.updated(1, menu=revisions.image(flash.BUILT[MENU].read_bytes()))
    steps = [offered(0), "menu: ready", "[down]", "menu: at 2", "[power]", "menu: checked: 0"]
    steps += ["menu: asked"] if case["starts"] == "yes" else ["menu: at 1", "!menu: asked"]
    name = f"revisions, {name}"
    return untouched(job, name, {FILE: file}, before, steps, revisions.fuses(job.folder, name, case))


def untouched(job, name, files, before, steps, chip=()):
    own = Card(job.folder, name, card.image(files, "exFAT")) if files else None
    wrong, _, log, after = job.play(name, before, steps, (*(own.drive if own else ()), *chip), True)
    if not wrong and (more := [part for part in flash.changed(before, after) if part != "iswrec"]):
        wrong = f"changed: {more}"
    if not wrong and own and not own.same():
        wrong = "the card is not the same"
    return name, wrong, log


def report(what, args, results):
    count = bad = 0
    for name, wrong, log, *_ in results:
        count += 1
        if wrong:
            bad += 1
            print(f"    {name}: {wrong}")
            print(f"      its log: {keep_log(args.logs, f'put back {name}', log)}")
    print(f"{'FAIL' if bad or not count else 'ok  '} {what}: {count - bad} of {count}", flush=True)
    return bad


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--some", type=int, default=1, help="cut the slot only at every so many steps. Those of the record and the header are all cut")
    args.add_argument("--pictures", type=pathlib.Path, help="a folder to keep the screens in")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = flash.parsed(args)
    flash.need("loader", MENU, HANGS, "one", "two")
    if args.pictures:
        args.pictures.mkdir(parents=True, exist_ok=True)
    began, bad = time.monotonic(), 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(6) as pool:
        job = Job(args, pathlib.Path(folder))
        runs = list(pool.map(lambda some: whole_run(job, *some), [(s, kind) for kind in card.KINDS for s in (0, 1)]))
        bad += report("put back with the keys, and both started", args, runs)
        bad += report("nothing written to a slot", args, pool.map(lambda some: untouched(job, *some), others(job)))
        bad += report("asked only for the reader's chip", args, pool.map(lambda some: on_a_chip(job, *some), revisions.cases().items()))
        shared = Card(job.folder, "shared", card.image({FILE: job.file}, "exFAT", True))
        found = [(run[3][0], run[3][1], *state) for run in runs[:2] if run[3] for state in states(job, *run[3])]
        in_slot = [state for state in found if state[2][:5] in ("erase", "write") and not state[2].startswith("write 0,")]
        found = in_slot[::args.some] + [state for state in found if state not in in_slot]
        bad += report("cut, and then finished", args, pool.map(lambda state: cut(job, shared, *state), found))
        if not shared.same():
            bad += 1
            print("FAIL the card is not the same after the cuts")
    print(f"put back: {job.starts} starts in {time.monotonic() - began:.0f} s, {bad or 'none'} with something else than expected{ends()}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
