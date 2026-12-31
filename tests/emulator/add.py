#!/usr/bin/env python3
"""Starts the flash as it is after each write of an addition, and after cuts inside each write, in an emulator. Then lets
otadata name the new firmware, as the boot menu does for a choice, and starts that.

Build first what install.py says. Then: tests/emulator/add.py --qemu <path to qemu-system-xtensa of eink-qemu>

The writes come from installer/core, so this needs cargo. It uses no reader and no network, and writes to files only.
A cut inside the table, which is written last when the second firmware comes, is not started: then a reader needs a second run
or its backup, and the plan says so.
"""
import argparse
import hashlib
import pathlib
import sys

import flash
import install
from emulator import FAILED, LIMIT

# name: the image in each slot, the slot that is chosen, and the one that the owner names, if any.
CASES = {
    "into the empty slot": (("one", None), 0, None),
    "over the second": (("one", "two"), 0, None),
    "over the first": (("one", "two"), 1, None),
    "over the first, which was chosen": (("one", "two"), 0, 0),
    "over the second, which was chosen": (("one", "two"), 1, 1),
}


def third(name="new"):
    """The second test app under another name of three letters, with its checksum and its hash made to fit."""
    image, old, new = bytearray(flash.BUILT["two"].read_bytes()), b"isw_test_two", f"isw_test_{name}".encode()
    at = image.index(old)
    image[at:at + len(old)] = new
    for a, b in zip(old, new):
        image[-33] ^= a ^ b
    image[-32:] = hashlib.sha256(image[:-32]).digest()
    return bytes(image)


def lists(case, program, folder):
    """The flash with inkswitch, the slot that is written, and the writes."""
    slots, chosen, asked = CASES[case]
    content = install.as_sold(slots, (chosen + 3, None))
    for _, offset, data in install.writes(program, folder / "install", content, [f"Firmware {app}" for app in slots if app]):
        content = install.applied(content, offset, data)
    (folder / "new.bin").write_bytes(third())
    more = [] if asked is None else [str(asked)]
    steps = install.list_writes(program, "add", folder / "add", content, folder / "new.bin", "New", *more)
    return content, 1 - chosen if asked is None else asked, steps


def states(case, program, folder):
    """Each flash that a cut can leave: a name, the content, the firmware that has to start, and that the menu opens."""
    slots, chosen, _ = CASES[case]
    content, slot, steps = lists(case, program, folder)
    starts = install.starts_after_a_stop(folder / "add")
    parts = [part for part, _, _ in steps]
    if ("Table" in parts) != (None in slots) or "Table" in parts[:-1]:
        sys.exit(f"{case}: the table is to be written last, and only when the second firmware comes: {parts}")
    now, stays = slots[chosen], slots[1 - slot]
    yield f"{case}: before", content, now, True
    skipped = None
    for i, (part, offset, data) in enumerate(steps):
        cuts = [0, 16] if part.startswith("Choice") else [len(data) * quarter // 4 for quarter in range(4)]
        for upto in cuts if starts[i] else []:
            yield f"{case}: {i} {part}, cut at {upto}", install.applied(content, offset, data, upto), now, True
        if part.startswith("Choice"):
            skipped = install.applied(content, offset, data)
        elif skipped and part.startswith("Firmware"):
            # A second run goes on with the image if only the record before it is missing.
            cut = install.applied(skipped, offset, data, len(data) // 2)
            yield f"{case}: {i} {part}, cut, and the record still names it", cut, now, True
        content = install.applied(content, offset, data)
        now = stays if part.startswith("Choice") else now
        yield f"{case}: {i} {part}, done", content, now, True
    place = flash.offsets()["otadata"][0]
    chosen_now = install.applied(content, place, flash.entry(20 + slot + 1).ljust(0x1000, b"\xff"))
    yield f"{case}: the new one is chosen", chosen_now, "new", True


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
    sys.exit(install.report("add", args, cases, lambda case, folder: states(case, program, folder)))


if __name__ == "__main__":
    main()
