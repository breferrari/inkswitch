#!/usr/bin/env python3
"""Starts the flash as it is after each write of a set-up of both slots, and after cuts inside each write, in an emulator.
Each time the firmware has to start that the plan names for a cut there.

Build first what install.py says. Then: tests/emulator/setup.py --qemu <path to qemu-system-xtensa of eink-qemu>

The writes come from installer/core, so this needs cargo. It uses no reader and no network, and writes to files only.
A cut inside the loader or the table is not started: then a reader needs its backup, and the plan says so.
"""
import argparse
import hashlib
import pathlib
import sys
import tomllib

import add
import flash
import install
from emulator import FAILED, LIMIT

BOTH, FIRST, SECOND = ("one", "two"), ("one", None), (None, "two")
# The image in each slot, the slot that runs, whether each slot gets a new one, and the slot that starts in the end.
ON_BOTH = [
    (BOTH, 0, (False, False), 1),
    (BOTH, 0, (True, False), 0),
    (BOTH, 0, (False, True), 1),
    (BOTH, 0, (True, True), 0),
    (BOTH, 1, (False, False), 0),
    (BOTH, 1, (True, False), 1),
    (BOTH, 1, (False, True), 1),
    (BOTH, 1, (True, True), 1),
]
SOLD = ON_BOTH + [
    (("unseen", "two"), 0, (True, True), 0),
    (("unseen", None), 0, (True, True), 1),
    (FIRST, 0, (False, False), 0),
    (FIRST, 0, (False, True), 1),
    (FIRST, 0, (True, True), 1),
    (SECOND, 1, (False, False), 0),
    (SECOND, 1, (True, False), 1),
    (SECOND, 1, (False, True), 1),
    (SECOND, 1, (True, True), 0),
]
THERE = ON_BOTH + [
    (("unseen", "two"), 0, (True, True), 0),
    (FIRST, 0, (False, True), 1),
    (FIRST, 0, (True, True), 0),
    (SECOND, 1, (True, False), 0),
    (SECOND, 1, (True, True), 1),
]


def words(kind, slots, runs, new, start):
    has = " and ".join(app or "empty" for app in slots)
    gets = " and ".join("new" if it else "keep" for it in new)
    return f"{kind}, {has}, slot {runs + 1} runs: {gets}, slot {start + 1} starts"


def unseen():
    """The first test app with the name and the version of a firmware that releases.toml has as not seen to work. While it goes,
    no record names it, and otadata still does: the loader and the menu meet the two as they differ."""
    entry = next(n for f in tomllib.loads((flash.ROOT / "profiles/releases.toml").read_text())["firmware"]
                 for n in f.get("not_seen_to_work", []))
    image = bytearray(flash.BUILT["one"].read_bytes())
    old = bytes(image[48:112])
    new = entry["version"].encode().ljust(32, b"\0") + entry["app_name"].encode().ljust(32, b"\0")
    image[48:112] = new
    for a, b in zip(old, new):
        image[-33] ^= a ^ b
    image[-32:] = hashlib.sha256(image[:-32]).digest()
    return entry["app_name"], bytes(image)


CASES = {words(kind, *case): (kind, *case) for kind, cases in (("as sold", SOLD), ("with inkswitch", THERE)) for case in cases}


def states(case, program, folder):
    """Each flash that a cut can leave: a name, the content, the firmware that has to start, and whether the menu opens."""
    kind, slots, runs, new, start = CASES[case]
    if "unseen" in slots:
        name, made = unseen()
        (folder / "unseen.bin").write_bytes(made)
        flash.BUILT[name] = folder / "unseen.bin"
        slots = tuple(name if app == "unseen" else app for app in slots)
    content = install.as_sold(slots, (runs + 3, None))
    menu = kind == "with inkswitch"
    if menu:
        names = [f"Firmware {app}" for app in slots if app]
        for _, offset, data in install.writes(program, folder / "install", content, names):
            content = install.applied(content, offset, data)
        # An install moves a single firmware into the first slot. Here it is to be in the second.
        if slots == SECOND:
            at = flash.offsets()
            two = flash.BUILT["two"].read_bytes()
            content = install.applied(content, at["app0"][0], b"\xff" * len(two))
            content = install.applied(content, at["app1"][0], two)
            content = install.applied(content, at["otadata"][0], flash.entry(20).ljust(0x1000, b"\xff"))
            content = install.applied(content, at["iswrec"][0], b"\xff" * 0x2000)
    names = ("new", "add")
    choices = []
    for i, name in enumerate(names):
        (folder / f"{name}.bin").write_bytes(add.third(name))
        choices += [str(folder / f"{name}.bin") if new[i] else "keep", f"Slot {i + 1}"]
    built = flash.BUILT["loader"], flash.BUILT["menu"]
    steps = install.list_writes(program, "setup", folder / "setup", content, *built, *choices, str(start))
    starts = install.starts_after_a_stop(folder / "setup")
    anchors = [line.split() for line in (folder / "setup/anchors.txt").read_text().splitlines()]

    def app(standing, slot):
        return names[slot] if standing == "New" else slots[runs] if standing in ("Runs", "Copied") else slots[slot]

    yield f"{case}: before", content, slots[runs], menu
    for i, ((part, offset, data), (standing, slot)) in enumerate(zip(steps, anchors, strict=True)):
        now = app(standing, int(slot))
        if starts[i]:
            # An entry of otadata has 32 bytes. Elsewhere the middle is as good as any place.
            for upto in (0, 16 if part.startswith("Choice") else len(data) // 2):
                yield f"{case}: {i} {part}, cut at {upto}", install.applied(content, offset, data, upto), now, menu
        content, menu = install.applied(content, offset, data), menu or part == "Table"
        # After a whole write the reader starts what a cut in the next one leaves, and at the end what the owner chose.
        if i + 1 < len(steps):
            after = app(anchors[i + 1][0], int(anchors[i + 1][1]))
        else:
            after = names[start] if new[start] else slots[start] or slots[runs]
        yield f"{case}: {i} {part}, done", content, after, menu


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = flash.parsed(args)
    flash.need("loader", "menu", "one", "two")
    if not install.STOCK.exists():
        sys.exit("ESP-IDF's own loader is not built yet. See --help.")
    program = install.build_list()
    cases = [case for case in CASES if args.only in case]
    sys.exit(install.report("setup", args, cases, lambda case, folder: states(case, program, folder)))


if __name__ == "__main__":
    main()
