#!/usr/bin/env python3
"""Lets the menu app write a firmware from an emulated card into a slot, cuts that at each step, and gives it files to refuse.

Build first what run.py says, and the menu app with the trial of the card, which no reader gets:

    mkdir -p menu/build/card
    idf.py -C menu -B menu/build/card -DISW_CARD_TRIAL=1 app

Then: tests/emulator/back.py --qemu <path to qemu-system-xtensa of eink-qemu>

It uses no reader and no network, and writes to files only. The cards are made here, too. A cut is not one of the emulator:
the menu app logs each erase and each write, and they are done here one by one to the flash as it was, the last one half.
"""
import argparse
import concurrent.futures
import itertools
import pathlib
import sys
import tempfile
import time

import card
import flash
import images
from emulator import FAILED, LIMIT, Emulator, ends, file_name, keep_log

NAME = "inkswitch/a firmware with a long name-2.1.0.bin".replace(" ", "_")
NEW, OTHER = "two", "one"  # what is on the card, and what is in the other slot
TARGETS = [(slot, named) for slot in (0, 1) for named in (0, 1)]  # the slot to write, and the one that otadata names
KINDS = [(kind, scattered) for kind in card.KINDS for scattered in (False, True)]


class Card:
    """The image of a card, which may be used by many emulators at once. It has to be the same at the end."""

    def __init__(self, folder, name, content):
        self.path, self.content = folder / f"{file_name(name)}.img", content
        self.path.write_bytes(content)
        self.drive = ["-drive", f"file={self.path},if=sd,format=raw,file.locking=off"]

    def same(self):
        return self.path.read_bytes() == self.content


class Run:
    """Starts a flash, and stops when `over` says so of the lines or the time is over. `wake` presses Power once the menu
    app sleeps."""

    def __init__(self, job, name, content, over, drive=(), wake=False):
        emulator = Emulator(job.qemu, job.folder, name, flash.MACHINE, content, extra=drive)
        try:
            came = True
            if wake:
                came = emulator.until(lambda: over(emulator.said()) or emulator.said()[-1:] == ["menu: sleep"], job.limit)
                if came and not over(emulator.said()):
                    emulator.press("power")
            if came:
                emulator.until(lambda: over(emulator.said()), job.limit)
            complaint = emulator.complaint()
        finally:
            emulator.end()
        self.said, self.log, self.flash = emulator.said(), emulator.text() + complaint, emulator.flash.read_bytes()
        emulator.flash.unlink()

    def has(self, *lines):
        return all(line in self.said for line in lines)


def came(begin, after=None):
    """Whether a line that begins so has come, behind the first `after` if that is given."""
    def over(said):
        behind = said if after is None else said[said.index(after):] if after in said else []
        return any(line.startswith(begin) for line in behind)
    return over


READY = came("menu: ready")
WOKE = "loader 5, wake"


class Job:
    def __init__(self, args, folder):
        self.qemu, self.limit, self.folder = args.qemu, args.limit, folder
        self.new = flash.BUILT[NEW].read_bytes()
        self.starts = 0

    def reader(self, slot, named, menu="menu", order="", inside=None):
        """An older and longer firmware is in the slot, or what is `inside`. The record knows the new one already, because the menu
        app writes the record when it finds one that it does not know, and that is not what is looked at here."""
        old = flash.BUILT[OTHER].read_bytes() + b"\x55" * 300000
        slots, known = [OTHER, OTHER], [("Other", "1", OTHER)] * 2
        slots[slot], known[slot] = inside or old, ("New", "2", NEW)
        orders = "sleep done done".ljust(0x200, "\0") + order
        return flash.image(named, slots, (), (flash.record(named, *known),), menu=menu, orders=orders)

    def run(self, *args, **more):
        self.starts += 1
        return Run(self, *args, **more)


def order(slot, more="", name=NAME):
    return f"back {slot} /{name} {more}".strip()


def steps(run):
    """What the menu app erased and wrote: where, and how much."""
    return [(line.split()[1], int(line.split()[2]), int(line.split()[3]))
            for line in run.said if line.startswith(("menu: erase ", "menu: write "))]


def done(content, at, new, step, half=False):
    what, offset, length = step
    here, length = at + offset, length // 2 if half else length
    bytes_ = b"\xff" * length if what == "erase" else new[offset:offset + length]
    return content[:here] + bytes_ + content[here + length:]


def with_menu(content, menu, order=""):
    """The same flash with the other menu app, and with another order."""
    at, size = flash.offsets()["menu"]
    orders = flash.offsets()["coredump"][0] + 0x200
    content = content[:at] + flash.BUILT[menu].read_bytes().ljust(size, b"\xff") + content[at + size:]
    return content[:orders] + order.encode().ljust(0x100, b"\0") + content[orders + 0x100:]


def whole_run(job, slot, named, kind, scattered):
    """Writes the slot, and gives the flash before it and each step."""
    name = f"slot {slot}, otadata names {named}, {kind}{', scattered' if scattered else ''}"
    own = Card(job.folder, name, card.image({NAME: job.new, "inkswitch/another.bin": b"no firmware"}, kind, scattered))
    before = job.reader(slot, named, "menu with the card", order(slot))
    run = job.run(name, before, READY, own.drive)
    at = flash.offsets()[f"app{slot}"][0]
    after = before
    for step in steps(run):
        after = done(after, at, job.new, step)
    wrong = None
    if not run.has("menu: card: open", "menu: back: done", f'menu: app{slot} is "New" "2"'):
        wrong = "it did not say that it is done"
    elif run.flash[at:at + len(job.new)] != job.new:
        wrong = "the slot is not the file"
    elif run.flash != after:
        wrong = "the flash is not what the steps in the log make of it"
    elif flash.changed(before, run.flash) != [f"app{slot}"]:
        wrong = f"changed: {flash.changed(before, run.flash)}"
    elif not own.same():
        wrong = "the card is not the same"
    if not wrong:
        # The released menu app starts it.
        content = with_menu(run.flash, "menu")
        started = job.run(name + ", started", content, came("test app: name="))
        want = (NEW, slot) if named == slot else (OTHER, named)
        if not started.said or not started.said[-1].startswith(f"test app: name=isw_test_{want[0]} partition=app{want[1]} "):
            wrong, run = f"after it, {want[0]} did not start from app{want[1]}", started
    own.path.unlink()
    return name, wrong, run, before


def look(job, name, content, slot, named, header):
    """A start by hand with the menu app as released: what it finds in a slot that a cut left."""
    kind = "other" if named != slot else "header" if header else "empty"
    ends = {"other": "test app: name=", "empty": "menu: ready", "header": f"menu: app{slot} does not start"}[kind]
    run, listed = job.run(name, content, came(ends)), f'menu: app{slot} is "New" "2"'
    if not run.has("loader 1, by hand", "inkswitch boot menu", "menu: ready"):
        return "the menu did not open", run
    if run.has(listed) != header:
        return f"the menu lists the slot: {not header}", run
    if kind == "other" and not run.said[-1].startswith(f"test app: name=isw_test_{OTHER} partition=app{named} start=1"):
        return "the other firmware did not start", run
    if kind == "empty" and not run.has("menu: nothing is chosen"):
        return "it does not say that nothing is chosen", run
    if kind == "header" and not run.has(ends):
        return "it does not say that the slot does not start", run
    return ("something was written" if run.flash != content else None), run


def cut(job, shared, name, content, slot, named, header, end):
    """What the owner finds after a cut, and then the order once more."""
    wrong, run = look(job, name, content, slot, named, header)
    if wrong:
        return name, wrong, run
    run = job.run(name + ", again", with_menu(content, "menu with the card", order(slot)), READY, shared.drive)
    if not run.has("menu: back: done"):
        return name, "the second run is not done", run
    wrong = None if run.flash == end else f"the second run ends with another {flash.changed(end, run.flash)}"
    return name, wrong, run


def cuts(job, shared, slot, named, before, found):
    at, content = flash.offsets()[f"app{slot}"][0], before
    end = with_menu(content, "menu with the card", order(slot))
    for step in found:
        end = done(end, at, job.new, step)
    for i, step in enumerate(found):
        name = f"slot {slot}, otadata names {named}, {i} {step[0]} {step[1]}"
        last = i == len(found) - 1
        yield job, shared, f"{name}, cut", with_menu(done(content, at, job.new, step, True), "menu"), slot, named, last, end
        content = done(content, at, job.new, step)
        if not last:
            yield job, shared, f"{name}, done", with_menu(content, "menu"), slot, named, False, end


def wake(job, slot, named, before, found, header):
    """After a cut, the next start by hand and then a wake."""
    name = f"slot {slot}, otadata names {named}, a wake after a cut {'in the last write' if header else 'before it'}"
    at, content = flash.offsets()[f"app{slot}"][0], before
    for step in found[:-1]:
        content = done(content, at, job.new, step)
    content = with_menu(done(content, at, job.new, found[-1], True) if header else content, "menu")
    run = job.run(name, content, came("test app: done" if named != slot else "menu: ready", WOKE), wake=True)
    after = run.said[run.said.index(WOKE):] if WOKE in run.said else []
    want = {True: f"test app: name=isw_test_{OTHER} partition=app{named} start=2", False: "inkswitch boot menu"}[named != slot]
    note = f"menu: app{slot} does not start" if header else "menu: nothing is chosen"
    wrong = None
    if len(after) < 2 or not after[1].startswith(want):
        wrong = f"the wake did not lead to: {want}"
    elif named == slot and note not in after:
        wrong = f"after the wake it does not say: {note}"
    elif run.flash != content:
        wrong = "something was written"
    return name, wrong, run


def refusals(job):
    """Files that must not come into a slot: a name, the card, the order, and what the menu app says."""
    new, room = job.new, flash.offsets()["app1"][1]
    good = {"hash-byte": "1", "hash": "right", "checksum": "right", "chip": "9", "length": "short"}
    broken = bytearray(new)
    broken[100000] ^= 1
    slot_long = images.made(NEW, {**good, "length": "slot"}, "app1")
    files = {
        "one bit is wrong": (bytes(broken), "refused, damaged"),
        "it is cut short": (new[:-1000], "refused, damaged"),
        "no firmware": (b"no firmware" * 1000, "refused, no firmware"),
        "for another chip": (images.made(NEW, {**good, "chip": "5"}, "app1"), "refused, for another chip"),
        "longer than the slot": (slot_long, "refused, too long"),
        "something is behind it": (new + b"more", "refused, something behind it"),
    }
    assert len(slot_long) == room + 32
    for name, (content, says) in files.items():
        yield name, card.image({NAME: content}, "exFAT"), order(1), f"menu: back: {says}"
    whole = card.image({NAME: new}, "FAT32")
    yield "another name", whole, order(1, name="inkswitch/none.bin"), "menu: card: no such file"
    yield "another folder", whole, order(1, name="elsewhere/none.bin"), "menu: card: no such file"
    yield "no file system", bytes(card.CARD_SECTORS * card.SECTOR), order(1), "menu: card: not readable"
    boot = card.START * card.SECTOR
    yield "a damaged file system", whole[:boot] + bytes(512) + whole[boot + 512:], order(1), "menu: card: not readable"
    yield "no card", None, order(1), "menu: card: no card"


def refused(job, name, content, what, says):
    own = Card(job.folder, name, content) if content else None
    before = job.reader(1, 0, "menu with the card", what, inside=job.new)
    run = job.run(name, before, READY, own.drive if own else ())
    wrong = None
    if not run.has(says):
        wrong = f"it did not say: {says}"
    elif run.flash != before:
        wrong = f"changed: {flash.changed(before, run.flash)}"
    elif own and not own.same():
        wrong = "the card is not the same"
    if own:
        own.path.unlink()
    return name, wrong, run


def as_loader(job, name, case):
    """The cases of whole.txt: written if the loader would start it, and refused if not."""
    content, name = images.made(NEW, case, "app1"), f"whole.txt, {name}"
    own = Card(job.folder, name, card.image({NAME: content}, "FAT32"))
    starts = case["starts"] == "yes"
    before = job.reader(1, 0, "menu with the card", order(1), inside=None if starts else job.new)
    run = job.run(name, before, READY, own.drive)
    own.path.unlink()
    at, wrong = flash.offsets()["app1"][0], None
    if starts:
        if not run.has("menu: back: done") or run.flash[at:at + len(content)] != content:
            wrong = "it was not written"
    elif not any(line.startswith("menu: back: refused") for line in run.said) or run.flash != before:
        wrong = "it was not refused"
    return name, wrong, run


def spoiled(job):
    """The card gives another byte after the check."""
    name = "another byte after the check"
    own = Card(job.folder, name, card.image({NAME: job.new}, "FAT32"))
    run = job.run(name, job.reader(1, 0, "menu with the card", order(1, "spoil")), READY, own.drive)
    own.path.unlink()
    at = flash.offsets()["app1"][0]
    if not run.has("menu: back: not the same"):
        return name, "it did not say that the slot is not the same", run
    return name, None if run.flash[at:at + 4096] == b"\xff" * 4096 else "the slot has a header", run


def report(what, args, results):
    count = bad = 0
    for name, wrong, run, *_ in results:
        count += 1
        if wrong:
            bad += 1
            print(f"    {name}: {wrong}")
            print(f"      its log: {keep_log(args.logs, f'back {name}', run.log)}")
    print(f"{'FAIL' if bad or not count else 'ok  '} {what}: {count - bad} of {count}", flush=True)
    return bad


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--some", type=int, default=1, help="cut only at every so many steps, and at the last one")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = flash.parsed(args)
    flash.need("loader", "menu", "menu with the card", NEW, OTHER)
    began, bad = time.monotonic(), 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(6) as pool:
        job = Job(args, pathlib.Path(folder))

        def all_of(function, *lists):
            return pool.map(lambda some: function(job, *some), itertools.chain(*lists))

        # Each kind of card, and each slot with each one that otadata names.
        runs = [(slot, named, *KINDS[i % len(KINDS)]) for i, (slot, named) in enumerate(TARGETS * 3)]
        wholes = list(all_of(whole_run, runs))
        bad += report("written from the card and started", args, wholes)
        bad += report("refused, and nothing written", args, all_of(refused, refusals(job)))
        bad += report("written or refused as the loader has it", args, all_of(as_loader, images.cases().items()))
        bad += report("not the same after the check", args, [spoiled(job)])
        if bad:
            sys.exit(1)

        found = {target: (before, steps(run)) for target, (_, _, run, before) in zip(TARGETS, wholes)}
        wakes = [(*target, *found[target], header) for target in TARGETS for header in (False, True)]
        bad += report("a wake after a cut", args, all_of(wake, wakes))
        shared = Card(job.folder, "shared", card.image({NAME: job.new}, "exFAT", True))
        states = [state for target in TARGETS for state in cuts(job, shared, *target, *found[target])]
        states = [state for i, state in enumerate(states) if i % args.some == 0 or state[6]]
        print(f"{len(states)} cuts, with two starts for each")
        bad += report("cut, and then written once more", args, pool.map(lambda state: cut(*state), states))
        if not shared.same():
            bad += 1
            print("FAIL the card is not the same after the cuts")
    print(f"back: {job.starts} starts in {time.monotonic() - began:.0f} s, {bad or 'none'} with something else than expected{ends()}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
