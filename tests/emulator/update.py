#!/usr/bin/env python3
"""Starts the flash as it is after each write of an update of inkswitch, and after cuts inside the menu app, in an emulator.

Build first what install.py says. Then: tests/emulator/update.py --qemu <path to qemu-system-xtensa of eink-qemu>

The writes come from installer/core, so this needs cargo. It uses no reader and no network, and writes to files only.
The build before the update is the one that is built, with another version in each of its two images. With --before and a
folder with the bootloader.bin and the inkswitch_menu.bin of an earlier build, it is that one.

Each case also starts the two mixed pairs: a cut between the writes leaves the earlier loader with the new menu app. A cut
inside the loader is not started: nothing starts then, and chip.py goes on from there.
"""
import argparse
import hashlib
import pathlib
import struct
import sys

import flash
import install
from emulator import FAILED, LIMIT

# name: the image in each slot, and the slot that is chosen, if there is one.
CASES = {
    "one alone": (("one", None), 0),
    "the first is chosen": (("one", "two"), 0),
    "the second is chosen": (("one", "two"), 1),
    "none is chosen": (("one", "two"), None),
}
# Where each kind of image has the text of its version, or of the ESP-IDF that built it.
VERSION = {"menu": 48, "loader": 40}


def another(name):
    """The image that is built, with another first letter in its version, and with the checksum and the hash that fit."""
    image = bytearray(flash.BUILT[name].read_bytes())
    at = VERSION[name]
    if not 0x20 < image[at] < 0x7F:
        sys.exit(f"No version at {at} of the {name}: {bytes(image[at:at + 16])}")
    image[at] ^= 1
    where, checksum = 24, 0xEF
    for _ in range(image[1]):
        length = struct.unpack("<I", image[where + 4:where + 8])[0]
        for byte in image[where + 8:where + 8 + length]:
            checksum ^= byte
        where += 8 + length
    body = len(image) - 32
    image[body - 1] = checksum
    image[body:] = hashlib.sha256(image[:body]).digest()
    return bytes(image)


def put(content, offset, data):
    return content[:offset] + data + content[offset + len(data):]


def before(case, program, folder, builds):
    """A flash with the earlier build of inkswitch on it."""
    slots, chosen = CASES[case]
    content = install.as_sold(slots, ((chosen or 0) + 3, None))
    for _, offset, data in install.writes(program, folder / "install", content, [f"Firmware {app}" for app in slots if app]):
        content = install.applied(content, offset, data)
    if chosen is None:
        content = put(content, flash.offsets()["otadata"][0], b"\xff" * 0x2000)
    loader, menu = builds
    return put(put(content, 0, loader.ljust(0x8000, b"\xff")), flash.offsets()["menu"][0], menu)


def states(case, program, folder, builds):
    """Each flash that a cut can leave: a name, the content, the firmware that has to start, and whether the menu opens."""
    slots, chosen = CASES[case]
    first = content = before(case, program, folder, builds)
    steps = install.list_writes(program, "update", folder / "update", content, flash.BUILT["loader"], flash.BUILT["menu"])
    if [part for part, *_ in steps] != ["Menu", "Loader"]:
        sys.exit(f"{case}: the list is {[part for part, *_ in steps]}")
    starts = install.starts_after_a_stop(folder / "update")

    def state(name, content, menu):
        # Every byte outside of the two parts is the owner's.
        parts = {part for part in flash.changed(first, content) if part not in ("loader", "menu")}
        if parts or first[0xFFF000:] != content[0xFFF000:]:
            sys.exit(f"{case}: {name} changed {parts}")
        # Without a choice the menu waits for one, and a loader without a menu takes the first slot.
        app = slots[chosen or 0] if chosen is not None or not menu else "nothing"
        return f"{case}: {name}", content, app, menu

    yield state("before", content, True)
    for i, (part, offset, data) in enumerate(steps):
        if starts[i]:
            for quarter in range(4):
                yield state(f"{i} {part}, cut at {quarter} of 4", install.applied(content, offset, data, len(data) * quarter // 4), False)
        else:
            yield state("the new loader with the earlier menu app", install.applied(first, offset, data), True)
        content = install.applied(content, offset, data)
        yield state(f"{i} {part}, done", content, True)


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--before", type=pathlib.Path, help="a folder with an earlier build")
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = flash.parsed(args)
    flash.need("loader", "menu", "one", "two")
    if not install.STOCK.exists():
        sys.exit("ESP-IDF's own loader is not built yet. See --help.")
    if args.before:
        builds = [(args.before / name).read_bytes() for name in ("bootloader.bin", "inkswitch_menu.bin")]
    else:
        builds = [another("loader"), another("menu")]
    program = install.build_list()
    cases = [c for c in CASES if args.only in c]
    sys.exit(install.report("update", args, cases, lambda case, folder: states(case, program, folder, builds)))


if __name__ == "__main__":
    main()
