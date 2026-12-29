#!/usr/bin/env python3
"""Starts the flash as it is after each write of a removal, and after cuts inside each write, in an emulator. And lets the
firmware that stayed update itself once inkswitch is gone.

Build first what install.py says. Then: tests/emulator/remove.py --qemu <path to qemu-system-xtensa of eink-qemu>

The writes come from installer/core, so this needs cargo. It uses no reader and no network, and writes to files only.
A cut inside the loader or the table is not started: then a reader needs a second run or its backup, and the plan says so.
"""
import argparse
import concurrent.futures
import pathlib
import sys
import tempfile
import time

import flash
import install
from emulator import FAILED, Emulator, file_name, keep_log

# name: the image in each slot as shipped, the slot that is chosen, and the one that stays.
CASES = {
    "one alone": (("one", None), 0, 0),
    "the first stays and was chosen": (("one", "two"), 0, 0),
    "the first stays, the second was chosen": (("one", "two"), 1, 0),
    "the second stays, the first was chosen": (("one", "two"), 0, 1),
    "the second stays and was chosen": (("one", "two"), 1, 1),
}
ORDERS = flash.offsets()["coredump"][0]


def lists(case, program, folder):
    """The flash as sold, the same with inkswitch, and the writes that take it off."""
    slots, chosen, keep = CASES[case]
    sold = now = install.as_sold(slots, (chosen + 3, None))
    for _, offset, data in install.writes(program, folder / "install", sold, [f"Firmware {app}" for app in slots if app]):
        now = install.applied(now, offset, data)
    (folder / "sold.bin").write_bytes(sold)
    return sold, now, install.list_writes(program, "remove", folder / "remove", now, folder / "sold.bin", str(keep))


def states(case, program, folder):
    """Each flash that a cut can leave: a name, the content, the firmware that has to start, and whether the menu opens."""
    slots, chosen, keep = CASES[case]
    _, content, steps = lists(case, program, folder)
    # What otadata names. Before the copy that is the kept slot, and after it the first one with the same firmware.
    now, menu = slots[chosen], True
    yield f"{case}: before", content, now, menu
    for i, (part, offset, data) in enumerate(steps):
        if part not in ("Loader", "Table"):
            cuts = [0, 16] if part.startswith("Choice") else [len(data) * quarter // 4 for quarter in range(4)]
            for upto in cuts:
                yield f"{case}: {i} {part}, cut at {upto}", install.applied(content, offset, data, upto), now, menu
        content = install.applied(content, offset, data)
        now, menu = slots[keep] if part.startswith("Choice") else now, menu and part != "Table"
        yield f"{case}: {i} {part}, done", content, now, menu


def updates(qemu, folder, case, program, limit):
    """The firmware that stayed writes its update into the other slot, and that one starts."""
    slots, _, keep = CASES[case]
    (own := folder / file_name(case)).mkdir()
    _, content, steps = lists(case, program, own)
    for _, offset, data in steps:
        content = install.applied(content, offset, data)
    content = install.applied(content, ORDERS, b"update done\0")
    began, emulator = time.monotonic(), Emulator(qemu, own, "update", "x4pro", content)
    try:
        while "test app: done" not in emulator.said() and time.monotonic() - began < limit and emulator.process.poll() is None:
            time.sleep(0.1)
        if "test app: done" not in emulator.said():
            emulator.no_end()
        complaint = emulator.complaint()
    finally:
        emulator.end()
    log = emulator.text() + complaint
    starts = [" ".join(s.split()[2:4]) for s in emulator.said() if s.startswith("test app: name=")]
    want = [f"name=isw_test_{slots[keep]} partition={slot}" for slot in ("app0", "app1")]
    return case, starts, want, log


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=60, help="seconds for each start")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = args.parse_args()
    flash.need("loader", "menu", "one", "two")
    if not install.STOCK.exists():
        sys.exit("ESP-IDF's own loader is not built yet. See --help.")
    program = install.build_list()
    cases = [c for c in CASES if args.only in c]
    bad = install.report("remove", args, cases, lambda case, folder: states(case, program, folder))
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(5) as pool:
        jobs = [pool.submit(updates, args.qemu, pathlib.Path(folder), case, program, args.limit) for case in cases]
        for case, got, want, log in (job.result() for job in jobs):
            print(f"{'ok  ' if got == want else 'FAIL'} {case}: the firmware that stayed updates itself")
            if got != want:
                bad = 1
                print(f"    {got}, and not {want}")
                print(f"      its log: {keep_log(args.logs, f'remove {case} update', log)}")
    sys.exit(bad)


if __name__ == "__main__":
    main()
