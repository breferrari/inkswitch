#!/usr/bin/env python3
"""Starts whole flash images in an emulator and compares what the loader and the apps say with what is expected.

Build first, in an ESP-IDF v5.5.5 shell, from the root of the repository:

    idf.py -C bootloader bootloader
    idf.py -C menu app
    idf.py -C tests/emulator/app -B tests/emulator/app/build/one -DISW_APP_NAME=one build
    idf.py -C tests/emulator/app -B tests/emulator/app/build/two -DISW_APP_NAME=two build

Then: tests/emulator/run.py --qemu <path to qemu-system-xtensa of eink-qemu>

It uses no reader and no network. docs/proofs/p6-emulator.md says which emulator, and what this can and cannot show.
"""
import argparse
import concurrent.futures
import pathlib
import re
import sys
import tempfile
import time

import flash
import images
import revisions
from emulator import FAILED, Emulator, keep_log, said
from flash import LATER, RECORD

# What the chip answers, from ESP-IDF's soc/reset_reasons.h, and what an app is told, from esp_system.h and esp_sleep.h.
# 12 is a software reset of the CPU, which is how esp_restart() does it on this chip.
POWER_ON, SOFTWARE, WAKE = "1, by hand", "12, restart", "5, wake"
APP_POWER_ON, APP_SOFTWARE, APP_WAKE = "reason=1 wake=0", "reason=3 wake=0", "reason=8 wake=4"


NO_RECORD = "record found 0"


def three_starts(name, partition, first=(SOFTWARE, APP_SOFTWARE)):
    """An app starts, restarts itself, sleeps, and wakes. The loader runs before each, and no menu comes between."""
    app = f"test app: name=isw_test_{name} partition={partition}"
    return [
        f"loader {first[0]}", f"{app} start=1 {first[1]}",
        f"loader {SOFTWARE}", f"{app} start=2 {APP_SOFTWARE}",
        f"loader {WAKE}", f"{app} start=3 {APP_WAKE}",
        "test app: done",
    ]


def menu(then, record=NO_RECORD, reset=POWER_ON):
    """The menu app opens, reads the record, and goes on by itself after its wait."""
    return [f"loader {reset}", "inkswitch boot menu", f"menu {record}", f"menu: {then}"]


NOT_CHOSEN = "nothing is chosen"
# Ends a case early. An image that is tried and does not start overwrites the memory in which the test app counts.
MORE = "and so on"
AT_ONCE = (POWER_ON, APP_POWER_ON)


# name: the slot that otadata names, the image in each slot, what is damaged, what has to be said,
# and then, if anything, what is in the two sectors of the record, and the partitions that the table does not have
CASES = {
    "a power-on opens the menu, a wake does not, slot 0": (
        0, ("one", "two"), (), menu("start app0") + three_starts("one", "app0")),
    "a power-on opens the menu, a wake does not, slot 1": (
        1, ("one", "two"), (), menu("start app1") + three_starts("two", "app1")),
    "otadata is empty": (None, ("one", "two"), (), menu(NOT_CHOSEN)),
    "a record": (None, ("one", "two"), (), menu(NOT_CHOSEN, "record found 2, sector 1, chosen 1"), (b"", RECORD)),
    "a record beside a later version": (
        None, ("one", "two"), (), menu(NOT_CHOSEN, "record found 3, sector 0, chosen 1"), (RECORD, LATER)),
    "only a later version": (None, ("one", "two"), (), menu(NOT_CHOSEN, "record found 1"), (LATER, b"")),
    "the chosen slot is empty": (1, ("one", None), (), menu(NOT_CHOSEN)),
    "the chosen slot is damaged": (
        1, ("one", "two"), ("app1",), menu("start app1") + menu("app1 does not start", reset=SOFTWARE)),
    "the menu app is damaged": (1, ("one", "two"), ("menu",), three_starts("two", "app1", AT_ONCE)),
    "the menu app and the chosen slot are damaged": (
        1, ("one", "two"), ("menu", "app1"), three_starts("one", "app0", AT_ONCE)[:2] + [MORE]),
    "no menu app, as while inkswitch is removed": (
        1, ("one", "two"), (), three_starts("two", "app1", AT_ONCE), (), ("menu", "iswrec")),
    "no menu app and an empty otadata": (
        None, ("one", "two"), (), three_starts("one", "app0", AT_ONCE), (), ("menu", "iswrec")),
}


def whole_cases():
    """The images of common/testdata/whole.txt, chosen in slot 1. With no menu app the loader alone says what starts."""
    for name, case in images.cases().items():
        expected = three_starts("two", "app1", AT_ONCE)
        if case["starts"] == "no":
            expected = three_starts("one", "app0", AT_ONCE)[:2] + [MORE]
        slots = ("one", images.made("two", case, "app1"))
        yield f"image: {name}", (1, slots, (), expected, (), ("menu", "iswrec"))


def revision_cases():
    """An image in slot 1 that names its limits, on a chip with the revisions of the case. The other slot has one without."""
    one, two = (flash.BUILT[app].read_bytes() for app in ("one", "two"))
    for name, case in revisions.cases().items():
        expected = three_starts("two", "app1", AT_ONCE)
        if case["starts"] == "no":
            expected = three_starts("one", "app0", AT_ONCE)[:2] + [MORE]
        slots = (revisions.image(one), revisions.image(two, case))
        yield f"revisions: {name}", (1, slots, (), expected, (), ("menu", "iswrec")), case


def starts(log):
    """What starts, without what the menu app says beside it."""
    return [line for line in said(log) if not re.match(r"menu: (app\d is|panel|shown|ready|at) ?", line)]


def start(qemu, folder, name, case, limit, chip=None):
    slot, slots, damaged, expected, *rest = case
    content = flash.image(slot, slots, damaged, *rest)
    stops_early = expected[-1] == MORE
    expected = expected[:-1] if stops_early else expected
    began, ended, emulator = time.monotonic(), None, Emulator(
        qemu, folder, name, "x4pro", content, revisions.fuses(folder, name, chip) if chip else ())
    try:
        # Look on for a moment after the last expected line, so that one start too many is seen.
        while time.monotonic() - began < limit and emulator.process.poll() is None:
            if ended is None and len(starts(emulator.text())) >= len(expected):
                ended = time.monotonic()
            if ended and time.monotonic() - ended > 2:
                break
            time.sleep(0.1)
        if ended is None:
            emulator.no_end()
        died, complaint = emulator.process.poll(), emulator.complaint()
    finally:
        emulator.end()
    text = emulator.text()
    if died is not None:
        text += f"\nThe emulator ended by itself, exit {died}: {complaint}"
    got = starts(text)[:len(expected)] if stops_early else starts(text)
    written = flash.changed(content, emulator.flash.read_bytes())
    return name, got == expected and died is None, expected, got, text, time.monotonic() - began, written


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=45, help="seconds for each case")
    args.add_argument("--logs", type=pathlib.Path, help="a folder to keep the images' logs in")
    args = args.parse_args()
    flash.need("loader", "table", "menu", "one", "two")

    chips = {name: chip for name, _, chip in revision_cases()}
    cases = {**CASES, **dict(whole_cases()), **{name: case for name, case, _ in revision_cases()}}
    bad = 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
        runs = [pool.submit(start, args.qemu, pathlib.Path(folder), n, c, args.limit, chips.get(n)) for n, c in cases.items()]
        for run in runs:
            name, ok, expected, got, text, seconds, written = run.result()
            print(f"{'ok  ' if ok else 'FAIL'} {name} ({seconds:.0f} s). Written to the flash: {', '.join(written) or 'nothing'}")
            if args.logs or not ok:
                kept = keep_log(args.logs or FAILED, f"run {name}", text)
            if not ok:
                bad += 1
                print(f"    its log: {kept}")
                print("  expected:", *expected, sep="\n    ")
                print("  got:", *(got or ["nothing"]), sep="\n    ")
                print("  end of the log:", *text.splitlines()[-15:], sep="\n    ")
    print(f"emulator: {len(cases) - bad} of {len(cases)} cases as expected")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
