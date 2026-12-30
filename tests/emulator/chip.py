#!/usr/bin/env python3
"""Lets the installer's own commands back up and change an emulated chip, through the real esptool.

Build first what install.py says. Then:

    tests/emulator/chip.py --qemu <path to qemu-system-xtensa of eink-qemu> --esptool <path to esptool 5.7 or later>

The chip is in download mode, behind a socket on this computer, so no USB port is opened and no reader can be reached.
Each case makes a backup, installs with a typed yes, compares the flash with the core's list, and starts it. Then the
same again with the emulator killed in the middle of a write, and a second run with the same backup, and with the
installer itself killed there: then the second run also removes the pieces of firmware that the first left. After that the backup
is restored: over inkswitch, over the table of another build, over a start that is damaged, and with the emulator killed in the middle too. The backup
of another reader is written, with a kill, and the reader's own brings it back. And inkswitch is
removed again, also with a kill: inside the loader in one case, and inside the copy of a firmware in the other. A third
firmware is added too, with a kill inside its image. And another build of inkswitch comes over an earlier one, with a kill
inside the loader in one case, and inside the menu app in the other. The table that marks both slots is cut too, in an
addition, an update and a set-up. Both slots are set up at once too, on a reader as sold
and over inkswitch, with a kill inside the menu app in one case, and inside the firmware that stays in the other.

What it does not show: a reset over USB, since a socket has none, and the reader's own flash chip. The emulator has a chip
of another maker, so the id of the reader's is put into esptool's answer here. Everything else is what esptool says.
"""
import argparse
import concurrent.futures
import dataclasses
import hashlib
import os
import pathlib
import re
import shutil
import socket
import stat
import subprocess
import sys
import tempfile
import time

import add
import flash
import install
import revisions
import update
from emulator import FAILED, LIMIT, ends, keep_log

CASES = ("one, second", "two, the second starts")
OWN = ((0x9000, 0xE000), (0xFD0000, 0x1000000))  # nvs, littlefs and coredump
# The table that inkswitch wrote until 2026-12-28.
EARLIER = ((1, 2, 0x9000, 0x5000, "nvs"), (1, 0, 0xE000, 0x2000, "otadata"), (0, 16, 0x10000, 0x7C0000, "app0"),
           (0, 17, 0x7D0000, 0x7C0000, "app1"), (0, 0, 0xF90000, 0x3E000, "menu"), (1, 0x40, 0xFCE000, 0x2000, "iswrec"),
           (1, 0x82, 0xFD0000, 0x14000, "littlefs"), (1, 3, 0xFE4000, 0x1C000, "coredump"))
# The installer starts nothing that is not named esptool.
WRAPPER = """#!{python}
import subprocess, sys
ran = subprocess.run([{esptool!r}, *sys.argv[1:]], stdin=subprocess.DEVNULL, capture_output=True, text=True)
sys.stdout.write(ran.stdout.replace("Manufacturer: 9d", "Manufacturer: 20").replace("Device: 6018", "Device: 4018"))
sys.stderr.write(ran.stderr)
sys.exit(ran.returncode)
"""


@dataclasses.dataclass
class Given:
    """What the parts of one case begin with. The backup is of the reader as sold."""
    sold: bytes
    installed: bytes
    removed: bytes
    added: bytes
    set_up: bytes
    both_new: bytes
    build: list
    menu: int
    keep: str
    backed_up: bool
    log: str


class Chip:
    """An emulated chip in download mode. Its flash is a file that stays when it ends."""

    def __init__(self, qemu, file, fuses=()):
        with socket.socket() as free:
            free.bind(("127.0.0.1", 0))
            self.port = free.getsockname()[1]
        self.process = subprocess.Popen(
            [qemu, "-machine", "x4pro", "-display", "none", "-nic", "none",
             "-global", "driver=esp32s3.gpio,property=strap_mode,value=0x07",
             "-drive", f"file={file},if=mtd,format=raw", "-serial", f"tcp:127.0.0.1:{self.port},server=on,wait=off",
             *fuses],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(1.5)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.kill()
        self.process.wait()


def command(program, chip, esptool, *args):
    return [program, str(chip.port), *args, "--esptool", esptool]


def ran(line, typed=""):
    done = subprocess.run(line, input=typed, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def ready(args, name, tools, folder):
    """A flash as sold, its backup by the installer, a build, and the flashes that have to come out."""
    program, writer, esptool = tools
    slots, sequences, _ = install.CASES[name]
    names = [f"Firmware {app}" for app in slots if app]
    sold = bytearray(install.as_sold(slots, sequences))
    sold[0x9000:0xE000] = os.urandom(0x5000)
    sold = want = bytes(sold)
    folder.mkdir()
    steps = install.writes(writer, folder / "install", sold, names)
    for _, offset, data in steps:
        want = install.applied(want, offset, data)
    (folder / "chip.bin").write_bytes(sold)
    gone, keep = want, len(names) - 1
    for _, offset, data in install.list_writes(writer, "remove", folder / "remove", want, folder / "chip.bin", str(keep)):
        gone = install.applied(gone, offset, data)
    (folder / "third.bin").write_bytes(add.third())
    added = want
    for _, offset, data in install.list_writes(writer, "add", folder / "add", want, folder / "third.bin", "New"):
        added = install.applied(added, offset, data)
    (folder / "fourth.bin").write_bytes(add.third("add"))
    built = flash.BUILT["loader"], flash.BUILT["menu"]
    set_up, both_new = sold, want
    # Both cases start the second slot, which stays in the first of these.
    for _, offset, data in install.list_writes(writer, "setup", folder / "setup", sold, *built, folder / "third.bin", "New", "keep", "Stays", "1"):
        set_up = install.applied(set_up, offset, data)
    for _, offset, data in install.list_writes(writer, "setup", folder / "both", want, *built, folder / "third.bin", "New", folder / "fourth.bin", "Other", "1"):
        both_new = install.applied(both_new, offset, data)
    build = folder / "build"
    build.mkdir()
    shutil.copy(flash.BUILT["loader"], build / "bootloader.bin")
    shutil.copy(flash.BUILT["menu"], build / "inkswitch_menu.bin")
    with Chip(args.qemu, folder / "chip.bin") as chip:
        code, log = ran(command(program, chip, esptool, "backup", str(folder / "backup.bin")))
    made = code == 0 and (folder / "backup.bin").read_bytes() == sold
    line = ["--build", str(build), *(x for n in names for x in ("--name", n))]
    menu = next(offset for part, offset, _ in steps if part == "Menu")
    return Given(sold, want, gone, added, set_up, both_new, line, menu, str(keep + 1), made, log)


def own_copy(folder, name, sold):
    """Files that one run may change, while the other runs."""
    (own := folder / name).mkdir()
    for file in ("backup.bin", "backup.bin.toml"):
        shutil.copy(folder / file, own / file)
    (own / "chip.bin").write_bytes(sold)
    return own, own / "chip.bin", str(own / "backup.bin")


def killed(chip, chip_file, line, step, at, program=False):
    """Runs it with a yes, and kills the emulator once the sector at `at` changes in the step whose line ends in `step`.

    With `program`, the installer is killed there and not the emulator."""
    before = chip_file.read_bytes()[at:at + 4096]
    run = subprocess.Popen(line, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    run.stdin.write("yes\n")
    run.stdin.close()
    log = ""
    with chip_file.open("rb") as now:
        for text in run.stdout:
            log += text
            if text.rstrip().endswith(step):
                until = time.monotonic() + 300  # esptool's work, on the computer's clock
                while time.monotonic() < until and os.pread(now.fileno(), 4096, at) == before:
                    time.sleep(0.01)
                (run if program else chip.process).kill()
    return run.wait(), log


def straight(args, name, tools, folder, given):
    """An install that nobody cuts, after one without a yes. Then the flash is started."""
    program, _, esptool = tools
    sold, want = given.sold, given.installed
    own, chip_file, backup = own_copy(folder, "straight", sold)
    line = ["install", "--backup", backup, *given.build]
    with Chip(args.qemu, chip_file) as chip:
        no, first = ran(command(program, chip, esptool, *line), "no\n")
        yield "without a yes nothing is written", no == 2 and chip_file.read_bytes() == sold, first
        yes, second = ran(command(program, chip, esptool, *line), "yes\n")
    got = chip_file.read_bytes()
    yield "the install ends well", yes == 0, second
    yield "the flash is what the core's list gives", got == want, ""
    yield "the firmwares' own partitions stay", all(got[a:b] == sold[a:b] for a, b in OWN), ""
    _, saw, planned, log = install.start(args.qemu, own, "start", got, install.CASES[name][2][2], True, args.limit)
    yield f"it starts: {saw}, and not {planned}", saw == planned, log


def cut(args, name, tools, folder, given):
    """The emulator is killed while the menu app is written, and the same command runs again."""
    program, _, esptool = tools
    sold, want = given.sold, given.installed
    _, chip_file, backup = own_copy(folder, "cut", sold)
    line = ["install", "--backup", backup, *given.build]
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), "the menu app", given.menu)
    left = chip_file.read_bytes()
    yield "the cut run says so", code == 1 and "Stopped at" in log and "with the same backup" in log, log
    yield "the cut was inside the list", left not in (sold, want), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second run goes on", code == 0 and "goes on where it stopped" in log, log
    yield "and ends in the same flash", chip_file.read_bytes() == want, ""


def program_cut(args, name, tools, folder, given):
    """The installer itself is killed while the menu app is written. The next run removes what it left, and goes on."""
    program, _, esptool = tools
    own, chip_file, backup = own_copy(folder, "program", given.sold)
    line = ["install", "--backup", backup, *given.build]
    pieces = own / "backup.bin.pieces"
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), "the menu app", given.menu, program=True)
    left = sorted(file.name for file in pieces.iterdir()) if pieces.exists() else []
    yield f"the kill leaves pieces: {left}", code < 0 and "lock" in left and any(n.endswith(".piece") for n in left), log
    yield "they are for their owner only", pieces.exists() and pieces.stat().st_mode & 0o77 == 0, ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second run goes on", code == 0 and "goes on where it stopped" in log, log
    yield "and ends in the same flash", chip_file.read_bytes() == given.installed, ""
    yield "and leaves no pieces", not pieces.exists(), ""


def restored(args, name, tools, folder, given):
    """The backup goes back over inkswitch, in one case with a start that is damaged."""
    program, _, esptool = tools
    sold, now = given.sold, given.installed
    if name == CASES[1]:
        now = b"\0" * 0x9000 + now[0x9000:]
    _, chip_file, backup = own_copy(folder, "restored", now)
    with Chip(args.qemu, chip_file) as chip:
        no, first = ran(command(program, chip, esptool, "restore", backup), "no\n")
        yield "without a yes nothing is restored", no == 2 and chip_file.read_bytes() == now, first
        yes, second = ran(command(program, chip, esptool, "restore", backup), "yes\n")
    yield "the restore ends well", yes == 0, second
    yield "the flash is the backup", chip_file.read_bytes() == sold, ""


def another_table(args, name, tools, folder, given):
    """The reader has inkswitch from a build whose table this one does not know. Only restore writes to it."""
    program, _, esptool = tools
    earlier = flash.table(EARLIER)
    now = given.installed[:0x8000] + earlier + given.installed[0x8000 + len(earlier):]
    _, chip_file, backup = own_copy(folder, "another-table", now)
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, "install", "--backup", backup, *given.build), "yes\n")
        yield "an install says what to do", code == 2 and "another build of inkswitch" in log, log
        yield "and writes nothing", chip_file.read_bytes() == now, ""
        code, log = ran(command(program, chip, esptool, "restore", backup), "yes\n")
    yield "the restore ends well", code == 0, log
    yield "the flash is the backup", chip_file.read_bytes() == given.sold, ""


def restore_cut(args, name, tools, folder, given):
    """The emulator is killed while the backup is written, and the same command runs again."""
    program, _, esptool = tools
    sold, now = given.sold, given.installed
    _, chip_file, backup = own_copy(folder, "restore-cut", now)
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, "restore", backup), "the whole flash.", 0)
    left = chip_file.read_bytes()
    yield "the cut restore says so", code == 1 and "The restore stopped" in log and "run this again" in log, log
    yield "the cut was inside the restore", left not in (sold, now), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, "restore", backup), "yes\n")
    yield "the second restore ends well", code == 0, log
    yield "and the flash is the backup", chip_file.read_bytes() == sold, ""


def other_reader(args, name, tools, folder, given):
    """The backup of another reader is written, with a cut. Then the reader's own backup brings it back."""
    program, _, esptool = tools
    own, chip_file, other = own_copy(folder, "other-reader", given.installed)
    # There is one emulated chip, so the address in the first backup is changed to that of another one.
    text = (own / "backup.bin.toml").read_text()
    address = re.search(r'^mac = "(.*)"$', text, re.M).group(1)
    (own / "backup.bin.toml").write_text(text.replace(address, "02:00:00:00:00:01"))
    mine = own / "own.bin"
    line = ["restore", other, "--other-reader", "--backup", str(mine)]
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, "restore", other), "yes\n")
        yield "without the option it is refused", code == 2 and "from another reader" in log, log
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), "the whole flash.", 0)
    yield "it made a backup of the reader as it was", mine.read_bytes() == given.installed, ""
    yield "the cut one says how to go on", code == 1 and "--other-reader --backup" in log, log
    yield "the cut was inside it", chip_file.read_bytes() not in (given.sold, given.installed), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
        yield "the second run ends well, with the first run's backup", code == 0 and "First, a full" not in log, log
        yield "the flash is the other reader's backup", chip_file.read_bytes() == given.sold, ""
        code, log = ran(command(program, chip, esptool, "restore", str(mine)), "yes\n")
    yield "its own backup brings it back", code == 0 and chip_file.read_bytes() == given.installed, log


def removal(folder, name, given):
    """A chip with inkswitch, and the command that takes it off. It has the originals of the backup, and makes a new one."""
    own, chip_file, backup = own_copy(folder, name, given.installed)
    return own, chip_file, ["remove", "--keep", given.keep, "--backup", str(own / "new.bin"), "--originals", backup]


def removed(args, name, tools, folder, given):
    """A removal that nobody cuts, after one without a yes."""
    program, _, esptool = tools
    own, chip_file, line = removal(folder, "removed", given)
    with Chip(args.qemu, chip_file) as chip:
        no, first = ran(command(program, chip, esptool, *line), "no\n")
        yield "without a yes nothing is removed", no == 2 and chip_file.read_bytes() == given.installed, first
        for made in own.glob("new.bin*"):
            made.unlink()
        yes, second = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the removal ends well", yes == 0, second
    yield "it made a backup of the reader as it was", (own / "new.bin").read_bytes() == given.installed, ""
    yield "the flash is what the core's list gives", chip_file.read_bytes() == given.removed, ""
    yield "the loader and the table are the first ones", chip_file.read_bytes()[:0x9000] == given.sold[:0x9000], ""


def remove_cut(args, name, tools, folder, given):
    """The emulator is killed inside the loader, or inside the copy of the firmware that stays. The same command runs again."""
    program, _, esptool = tools
    _, chip_file, line = removal(folder, "remove-cut", given)
    step, at = ("the loader", 0) if name == CASES[0] else ("a firmware into the first slot", 0x10000)
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), step, at)
    left = chip_file.read_bytes()
    yield "the cut removal says so", code == 1 and "Stopped at" in log and "run this again" in log, log
    yield "the cut was inside the removal", left not in (given.installed, given.removed), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second removal goes on", code == 0 and "goes on where it stopped" in log, log
    yield "and ends in the same flash", chip_file.read_bytes() == given.removed, ""


def addition(folder, name, given):
    """A chip with inkswitch, and the command that adds a third firmware."""
    own, chip_file, _ = own_copy(folder, name, given.installed)
    return own, chip_file, ["add", str(folder / "third.bin"), "--backup", str(own / "new.bin"), "--name", "New"]


def added(args, name, tools, folder, given):
    """An addition that nobody cuts. The firmware that was chosen still starts after it."""
    program, _, esptool = tools
    own, chip_file, line = addition(folder, "added", given)
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    got = chip_file.read_bytes()
    yield "the addition ends well", code == 0, log
    yield "it made a backup of the reader as it was", (own / "new.bin").read_bytes() == given.installed, ""
    yield "the flash is what the core's list gives", got == given.added, ""
    _, saw, planned, log = install.start(args.qemu, own, "start", got, install.CASES[name][2][2], True, args.limit)
    yield f"it starts: {saw}, and not {planned}", saw == planned, log


def add_by_revision(args, name, tools, folder, given):
    """A chip with the revisions of each case in revisions.txt that is refused, and of two that a fuse lets through. The loader
    was given the same chips by run.py. So the installer reads the bits that ESP-IDF reads."""
    program, _, esptool = tools
    cases = {n: c for n, c in revisions.cases().items() if c["starts"] == "no" or n.endswith("with-its-highest-lifted")}
    half = sorted(cases)[CASES.index(name)::len(CASES)]
    for case in half:
        own, chip_file, line = addition(folder, f"add-{case}", given)
        image = own / "limits.bin"
        image.write_bytes(revisions.image(add.third(), cases[case]))
        line = [str(image) if part.endswith("third.bin") else part for part in line]
        with Chip(args.qemu, chip_file, revisions.fuses(own, "chip", cases[case])) as chip:
            code, log = ran(command(program, chip, esptool, *line), "no\n")
        refused = "for another revision of the chip or of its fuses" in log
        asked = "Type yes" in log
        yield f"{case}: refused or asked as the loader has it", (refused, asked) == (cases[case]["starts"] == "no", cases[case]["starts"] == "yes"), log
        yield f"{case}: nothing was written", chip_file.read_bytes() == given.installed, log


def add_cut(args, name, tools, folder, given):
    """The emulator is killed inside the new image, and the same command runs again."""
    program, _, esptool = tools
    _, chip_file, line = addition(folder, "add-cut", given)
    slot, at = ("first", 0x10000) if name == CASES[1] else ("second", flash.offsets()["app1"][0])
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), f"a firmware into the {slot} slot", at)
    left = chip_file.read_bytes()
    yield "the cut addition says so", code == 1 and "Stopped at" in log and "run this again" in log, log
    yield "the cut was inside the addition", left not in (given.installed, given.added), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second addition goes on", code == 0 and "goes on where it stopped" in log, log
    yield "and ends in the same flash", chip_file.read_bytes() == given.added, ""


def unmarked(content):
    """The same flash with both slots open for writes, as inkswitch left two firmwares until 2026-12-30."""
    table, entries = bytearray(content[0x8000:0x9000]), 0
    while table[32 * entries:32 * entries + 2] == b"\xaa\x50":
        table[32 * entries + 28:32 * entries + 32] = bytes(4)
        entries += 1
    table[32 * entries + 16:32 * entries + 32] = hashlib.md5(table[:32 * entries]).digest()
    return install.applied(content, 0x8000, bytes(table))


def table_cut(args, name, tools, folder, given):
    """The emulator is killed inside the table, which a command writes last to mark both slots. Nothing starts then, and the
    same command mends it: an addition in one case, and in the other an update that has nothing else to do."""
    if name == CASES[0]:
        _, chip_file, line = addition(folder, "table-cut", given)
        yield from cut_in_the_table(args, tools, chip_file, line, given.added)
        yield from mended(args, tools, chip_file, line, given.added)
    else:
        own, chip_file, _ = own_copy(folder, "table-cut", unmarked(given.installed))
        line = ["update", *given.build[:2], "--backup", str(own / "new.bin")]
        yield from cut_in_the_table(args, tools, chip_file, line, given.installed)
        yield from mended(args, tools, chip_file, line, given.installed)


def set_up_table_cut(args, name, tools, folder, given):
    """The same with a set-up of two new firmwares, over inkswitch from before the mark. It does not go on after such a cut. It
    names the way back, and that brings the reader back as it was."""
    before = unmarked(given.installed)
    own, chip_file, _ = own_copy(folder, "set-up-table-cut", before)
    line = both_new(folder, own / "new.bin", given)
    yield from cut_in_the_table(args, tools, chip_file, line, given.both_new)
    program, _, esptool = tools
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
        yield "the second set-up names the way back", code != 0 and "inkswitch restore" in log and "Nothing was written" in log, log
        code, log = ran(command(program, chip, esptool, "restore", str(own / "new.bin")), "yes\n")
    yield "and that brings back the reader as it was", code == 0 and chip_file.read_bytes() == before, log


def mended(args, tools, chip_file, line, want):
    """The same command once more."""
    program, _, esptool = tools
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second run ends well", code == 0, log
    yield "and in the same flash", chip_file.read_bytes() == want, ""


def cut_in_the_table(args, tools, chip_file, line, want):
    """Kills the emulator in the last write, the table."""
    program, _, esptool = tools
    yield "the slots are open before it, and not after", chip_file.read_bytes()[0x8000:0x9000] != want[0x8000:0x9000], ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), "the partition table", 0x8000)
    # It is one sector, and the kill may come after it. So it is made what a cut leaves: erased.
    left = install.applied(chip_file.read_bytes(), 0x8000, b"\xff" * 0x1000)
    chip_file.write_bytes(left)
    yield "the cut run says that a reset does not help", code == 1 and "Stopped at" in log and "Reset does not help" in log, log
    yield "all but the table is written then", install.applied(left, 0x8000, want[0x8000:0x9000]) == want, ""


def newer(folder, name, given):
    """A chip with an earlier build of inkswitch, and the command that brings the one that is built."""
    now = update.put(given.installed, 0, update.another("loader").ljust(0x8000, b"\xff"))
    now = update.put(now, given.menu, update.another("menu"))
    own, chip_file, _ = own_copy(folder, name, now)
    return own, chip_file, now, ["update", *given.build[:2], "--backup", str(own / "new.bin")]


def updated(args, name, tools, folder, given):
    """An update that nobody cuts, and the same once more. All else on the flash is as it was, and it starts."""
    program, _, esptool = tools
    own, chip_file, now, line = newer(folder, "updated", given)
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
        yield "the update ends well", code == 0, log
        yield "it made a backup of the reader as it was", (own / "new.bin").read_bytes() == now, ""
        yield "the flash has the new build, and all else is as it was", chip_file.read_bytes() == given.installed, ""
        line[-1] = str(own / "another.bin")
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
        yield "the next one finds nothing to do", code == 0 and "already" in log and not (own / "another.bin").exists(), log
    _, saw, planned, log = install.start(args.qemu, own, "start", chip_file.read_bytes(), install.CASES[name][2][2], True, args.limit)
    yield f"it starts: {saw}, and not {planned}", saw == planned, log


def update_cut(args, name, tools, folder, given):
    """The emulator is killed inside the loader or inside the menu app, and the same command runs again."""
    program, _, esptool = tools
    _, chip_file, now, line = newer(folder, "update-cut", given)
    step, at = ("the loader", 0) if name == CASES[0] else ("the menu app", given.menu)
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), step, at)
    left = chip_file.read_bytes()
    yield "the cut update says so", code == 1 and "Stopped at" in log and "run this again" in log, log
    yield "the cut was inside the update", left not in (now, given.installed), ""
    yield "it touched the loader and the menu app alone", set(flash.changed(now, left)) <= {"loader", "menu"}, ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second update ends well", code == 0, log
    yield "and in the same flash", chip_file.read_bytes() == given.installed, ""


def setting_up(folder, name, given):
    """A chip as sold, and the command that puts inkswitch and a third firmware beside the one in the second slot."""
    (own := folder / name).mkdir()
    (chip_file := own / "chip.bin").write_bytes(given.sold)
    line = ["setup", "--backup", str(own / "new.bin"), *given.build[:2], "--first", str(folder / "third.bin"), "--first-name", "New",
            "--second", "keep", "--second-name", "Stays"]
    return own, chip_file, line


def both_new(folder, backup, given):
    """The command that puts two new firmwares on a reader."""
    return ["setup", "--backup", str(backup), *given.build[:2], "--first", str(folder / "third.bin"), "--first-name", "New",
            "--second", str(folder / "fourth.bin"), "--second-name", "Other", "--start", "2"]


def set_up(args, name, tools, folder, given):
    """A set-up of a reader as sold that nobody cuts, and then one with two new firmwares. One backup and one yes each."""
    program, _, esptool = tools
    own, chip_file, line = setting_up(folder, "set-up", given)
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    got = chip_file.read_bytes()
    yield "the set-up ends well", code == 0 and log.count("Type yes") == 1, log
    yield "it made a backup of the reader as it was", (own / "new.bin").read_bytes() == given.sold, ""
    yield "it saved the originals", (own / "new.bin.originals").read_bytes() == given.sold[:0x9000], ""
    yield "the flash is what the core's list gives", got == given.set_up, ""
    yield "the firmwares' own partitions stay", all(got[a:b] == given.sold[a:b] for a, b in OWN), ""
    _, saw, planned, text = install.start(args.qemu, own, "start", got, "two", True, args.limit)
    yield f"it starts: {saw}, and not {planned}", saw == planned, text

    chip_file.write_bytes(given.installed)
    line = both_new(folder, own / "next.bin", given)
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the one with two new firmwares ends well", code == 0, log
    yield "and in the flash that the core's list gives", chip_file.read_bytes() == given.both_new, ""
    _, saw, planned, text = install.start(args.qemu, own, "again", chip_file.read_bytes(), "add", True, args.limit)
    yield f"it starts: {saw}, and not {planned}", saw == planned, text


def set_up_cut(args, name, tools, folder, given):
    """The emulator is killed inside the menu app, or inside the firmware that stays. The same command runs again."""
    program, _, esptool = tools
    _, chip_file, line = setting_up(folder, "set-up-cut", given)
    step, at = ("the menu app", given.menu) if name == CASES[0] else ("a firmware into the second slot", flash.offsets()["app1"][0])
    with Chip(args.qemu, chip_file) as chip:
        code, log = killed(chip, chip_file, command(program, chip, esptool, *line), step, at)
    left = chip_file.read_bytes()
    yield "the cut set-up says so", code == 1 and "Stopped at" in log and "run this again" in log, log
    yield "the cut was inside the set-up", left not in (given.sold, given.set_up), ""
    with Chip(args.qemu, chip_file) as chip:
        code, log = ran(command(program, chip, esptool, *line), "yes\n")
    yield "the second set-up goes on, with the first backup", code == 0 and "goes on where it stopped" in log and "First, a full" not in log, log
    yield "and ends in the same flash", chip_file.read_bytes() == given.set_up, ""


PARTS = (straight, cut, program_cut, restored, another_table, restore_cut, other_reader, removed, remove_cut, added,
         add_by_revision, add_cut, table_cut, updated, update_cut, set_up, set_up_cut, set_up_table_cut)


def together(args, tools, folder):
    """All parts of all cases, eight at a time: each keeps a processor or more busy."""
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        begun = [pool.submit(ready, args, name, tools, folder / str(i)) for i, name in enumerate(CASES)]
        given = [job.result() for job in begun]
        jobs = [[pool.submit(seen_in, part, args, name, tools, folder / str(i), given[i]) for part in PARTS if args.only in part.__name__]
                for i, name in enumerate(CASES)]
        for name, start, parts in zip(CASES, given, jobs):
            yield name, [("the backup is made", start.backed_up, start.log), *(seen for job in parts for seen in job.result())]


def seen_in(part, *rest):
    """What was looked at in one part: what it is, whether it is so, and the log."""
    return list(part(*rest))


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--esptool", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--only", default="", help="parts with this text in their name, such as restore")
    args.add_argument("--logs", type=pathlib.Path, help="a folder to keep the logs in")
    args = args.parse_args()
    flash.need("loader", "menu", "one", "two")
    installer = flash.ROOT / "installer"
    subprocess.run(["cargo", "build", "-q", "-p", "inkswitch", "--features", "untried", "--example", "emulated_chip"],
                   cwd=installer, check=True)
    program, writer = installer / "target/debug/examples/emulated_chip", install.build_list()
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        esptool = folder / "esptool"
        esptool.write_text(WRAPPER.format(python=sys.executable, esptool=str(pathlib.Path(args.esptool).resolve())))
        esptool.chmod(esptool.stat().st_mode | stat.S_IXUSR)
        results = list(together(args, (str(program), writer, str(esptool)), folder))
    for name, seen in results:
        faults = [what for what, true, _ in seen if not true]
        print(f"{'FAIL' if faults else 'ok  '} {name}: {len(seen) - len(faults)} of {len(seen)}")
        for fault in faults:
            print(f"    not so: {fault}")
        if args.logs or faults:
            print(f"    its log: {keep_log(args.logs or FAILED, f'chip {name}', chr(10).join(log for *_, log in seen))}")
    print(f"chip: {sum(true for _, seen in results for _, true, _ in seen)} of {sum(len(seen) for _, seen in results)}{ends()}")
    sys.exit(1 if any(not true for _, seen in results for _, true, _ in seen) else 0)


if __name__ == "__main__":
    main()
