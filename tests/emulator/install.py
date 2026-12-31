#!/usr/bin/env python3
"""Starts the flash as it is after each write of an install, and after a cut inside each write, in an emulator.

Build first what run.py says, and the loader that stands for the shipped one, which is ESP-IDF's own:

    idf.py -C tests/emulator/app -B tests/emulator/app/build/one -DISW_APP_NAME=one bootloader

Then: tests/emulator/install.py --qemu <path to qemu-system-xtensa of eink-qemu>

The writes come from installer/core, so this needs cargo. It uses no reader and no network, and writes to files only.
A cut is started where the core's lead says that the reader starts after a stop there. That is each but the one inside the
loader or the table: then a reader needs its backup, and the plan says so.
"""
import argparse
import concurrent.futures
import pathlib
import subprocess
import sys
import tempfile
import tomllib

import flash
from emulator import FAILED, LIMIT, Emulator, ends, keep_log

PROFILE = flash.TABLE.parent
STOCK = flash.ROOT / "tests/emulator/app/build/one/bootloader/bootloader.bin"
KINDS = {"nvs": (1, 2), "otadata": (1, 0), "app0": (0, 0x10), "app1": (0, 0x11), "littlefs": (1, 0x83), "coredump": (1, 3)}

# name: the image in each slot as shipped, the sequences in otadata's two sectors, and which firmware starts before the
# first write, while the list runs, and at its end. The app says which image it is.
CASES = {
    "one, first": (("one", None), (1, None), ("one", "one", "one")),
    "one, first, and otadata names the empty slot": (("one", None), (3, 4), ("one", "one", "one")),
    "one, second": ((None, "two"), (3, 4), ("two", "two", "two")),
    "one, second, and otadata is empty": ((None, "two"), (None, None), ("two", "two", "two")),
    "two, the first starts": (("one", "two"), (5, 4), ("one", "one", "one")),
    "two, the second starts": (("one", "two"), (None, 2), ("two", "one", "two")),
    "two, and otadata is empty": (("one", "two"), (None, None), ("one", "one", "one")),
}


def as_sold(slots, sequences):
    table = tomllib.loads((PROFILE / "reader.toml").read_text())["table_as_shipped"]
    content = bytearray(b"\xff" * flash.FLASH_BYTES)

    def put(offset, data):
        content[offset:offset + len(data)] = data

    put(0, STOCK.read_bytes())
    put(0x8000, flash.table((*KINDS[name], p["offset"], p["size"], name) for name, p in table.items()))
    for i, sequence in enumerate(sequences):
        put(table["otadata"]["offset"] + i * 0x1000, flash.entry(sequence) if sequence else b"")
    for name, app in zip(("app0", "app1"), slots):
        put(table[name]["offset"], flash.BUILT[app].read_bytes() if app else b"")
    put(table["coredump"]["offset"], b"done\0")
    return bytes(content)


def list_writes(program, what, folder, content, *more):
    """The core's list for this flash: what each write is, where it begins, and its bytes."""
    folder.mkdir(exist_ok=True)
    (folder / "flash.bin").write_bytes(content)
    ran = subprocess.run([program, what, PROFILE, folder, folder / "flash.bin", *more], capture_output=True, text=True)
    if ran.returncode:
        sys.exit(f"The core made no list: {ran.stderr}")
    lines = [line.split(maxsplit=3) for line in (folder / "list.txt").read_text().splitlines()]
    return [(part, int(offset, 0), (folder / f"{i}.bin").read_bytes()) for i, offset, _, part in lines]


def starts_after_a_stop(folder, nothing=0):
    """For each write of the list in this folder: whether the lead says that the reader starts after a stop there. A script
    then starts what a cut leaves there. The lead skips a write whose bytes are there already. `nothing` is how many writes come
    first in which the plan says that nothing starts yet."""
    lines = [line.split(maxsplit=3) for line in (folder / "list.txt").read_text().splitlines()]
    for i, _, state, part in lines:
        # A yes that is wrong shows as a start that fails. A no would only leave starts out.
        if (state == "MayNotStart") != (part in ("Loader", "Table") or int(i) < nothing):
            sys.exit(f"The lead says {state} for a stop at write {i}, {part}")
    return [state != "MayNotStart" for _, _, state, _ in lines]


def writes(program, folder, content, names):
    return list_writes(program, "install", folder, content, flash.BUILT["loader"], flash.BUILT["menu"], *names)


def build_list():
    """The program that gives the core's lists."""
    installer = flash.ROOT / "installer"
    subprocess.run(["cargo", "build", "-q", "-p", "inkswitch-core", "--example", "list_writes"], cwd=installer, check=True)
    return installer / "target/debug/examples/list_writes"


def applied(content, offset, data, upto=None):
    """The flash after a write, or after one that was cut: everything erased, and written up to there."""
    done = data if upto is None else data[:upto].ljust(len(data), b"\xff")
    return content[:offset] + done + content[offset + len(data):]


def states(case, program, folder):
    """Each flash that a cut can leave: a name, the content, the firmware that has to start, and whether the menu opens."""
    slots, sequences, (before, during, end) = CASES[case]
    content = as_sold(slots, sequences)
    steps = writes(program, folder, content, [f"Firmware {app}" for app in slots if app])
    starts = starts_after_a_stop(folder)
    now, menu = before, False
    yield f"{case}: before", content, now, menu
    for i, (part, offset, data) in enumerate(steps):
        if part == "Table":
            # Not a step of the list: the shipped loader with our table, which the other order would leave. The menu does
            # not open then. It says only what ESP-IDF's own loader does, and not the one that a reader is sold with.
            other = applied(content, 0, STOCK.read_bytes().ljust(0x8000, b"\xff"))
            yield f"{case}: the table before the loader", applied(other, offset, data), now, False
        if starts[i]:
            # An entry of otadata has 32 bytes. Elsewhere the middle is as good as any place.
            middle = 16 if part.startswith("Choice") else len(data) // 2
            yield f"{case}: {i} {part}, erased", applied(content, offset, data, 0), now, menu
            yield f"{case}: {i} {part}, half", applied(content, offset, data, middle), now, menu
        content = applied(content, offset, data)
        now, menu = {"Choice(0)": during, "Choice(1)": end}.get(part, now), menu or part == "Table"
        yield f"{case}: {i} {part}, done", content, now, menu


def start(qemu, folder, name, content, app, menu, limit):
    """Presses nothing. A menu that opens starts the chosen firmware by itself after its wait."""
    emulator = Emulator(qemu, folder, name, "x4pro", content)

    def started():
        return [s for s in emulator.said() if s.startswith("test app: name=")]

    try:
        emulator.until(started, limit)
        said = started()
        complaint = emulator.complaint()
    finally:
        emulator.end()
        emulator.flash.unlink()
    log = emulator.text() + complaint
    got = said[0].split()[2].removeprefix("name=").removeprefix("isw_test_") if said else "nothing"
    # The installer leaves the versions to the menu, and both test firmwares have one.
    if any(line.startswith("menu: app") and line.endswith('""') for line in log.splitlines()):
        got += ", and the menu shows no version"
    opened = "inkswitch boot menu" in log
    return name, (got, opened), (app, menu), log


def report(what, args, cases, states):
    """Starts each flash that `states` gives for a case and a folder, and says which did something else."""
    count = bad = 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(6) as pool:
        folder = pathlib.Path(folder)
        for case in cases:
            jobs = [pool.submit(start, args.qemu, folder, name, content, app, menu, args.limit)
                    for name, content, app, menu in states(case, folder)]
            wrong = [r for r in (job.result() for job in jobs) if r[1] != r[2]]
            print(f"{'FAIL' if wrong else 'ok  '} {case}: {len(jobs) - len(wrong)} of {len(jobs)} starts")
            for name, got, want, log in wrong:
                print(f"    {name}: (firmware, menu opened) is {got}, and not {want}")
                print(f"      its log: {keep_log(args.logs, f'{what} {name}', log)}")
            count, bad = count + len(jobs), bad + len(wrong)
    print(f"{what}: {count - bad} of {count} starts as expected{ends()}")
    return 1 if bad else 0


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--logs", type=pathlib.Path, default=FAILED, help="a folder to keep the logs of failures in")
    args = args.parse_args()
    flash.need("loader", "menu", "one", "two")
    if not STOCK.exists():
        sys.exit("ESP-IDF's own loader is not built yet. See --help.")
    program = build_list()
    sys.exit(report("install", args, [c for c in CASES if args.only in c], lambda case, folder: states(case, program, folder)))


if __name__ == "__main__":
    main()
