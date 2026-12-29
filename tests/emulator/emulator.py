"""One emulated reader: starts it, presses its buttons, and reads its log and its screen. The other scripts here use it."""
import pathlib
import re
import socket
import struct
import subprocess
import time
import zlib

def said(log):
    """The lines that count, in order, with the loader's shortened. Not the last one while it is still being written."""
    found = []
    log = log[:log.rfind("\n") + 1]
    for line in log.splitlines():
        if m := re.search(r"inkswitch loader: reset reason (\d+, (?:by hand|restart|wake))", line):
            found.append(f"loader {m[1]}")
        elif m := re.search(r"menu record: (found .*|cannot be read)", line):
            found.append(f"menu record {m[1].strip()}")
        elif m := re.search(r"test app: .*|inkswitch boot menu|menu: .*", line):
            found.append(m[0].strip())
    return found


def read_ppm(path):
    """Width, height, and one byte for each pixel: 1 is dark."""
    data = path.read_bytes()
    m = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    if not m:
        return None
    width, height = int(m[1]), int(m[2])
    green = data[m.end() + 1::3]
    return (width, height, bytes(g < 128 for g in green)) if len(green) == width * height else None


def png(picture):
    width, height, dark = picture

    def part(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    rows = b"".join(b"\0" + bytes(sum((1 - dark[y * width + x + i]) << 7 - i for i in range(8)) for x in range(0, width, 8))
                    for y in range(height))
    return (b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 1, 0, 0, 0, 0)) +
            part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b""))


def file_name(name):
    return re.sub(r"\W+", "-", name)


# The chip's RTC counter: this many ticks a second in the emulator.
TICKS = 136000
# Where the log of a failure goes if nobody names a folder. Git ignores it.
FAILED = pathlib.Path(__file__).parent / "build" / "failed"


class Emulator:
    """Its clock runs several times as fast as a reader's, and on a busy computer it may stand still for a while. So what
    a hand does is counted on that clock, which is read through the chip's memory, and never on the computer's."""

    def __init__(self, qemu, folder, name, machine, content, extra=(), icount="shift=0,sleep=off"):
        self.base = folder / file_name(name)
        self.keys = f"/machine/{machine.split(',')[0]}-keys"
        self.flash, self.log = self.base.with_suffix(".bin"), self.base.with_suffix(".log")
        self.flash.write_bytes(content)
        self.log.touch()
        ours, theirs = socket.socketpair()
        self.short = []  # what ended before its time, in words
        self.monitor = ours
        self.monitor.settimeout(20)
        self.output = self.base.with_suffix(".out").open("w+")
        door, ours_too = socket.socketpair()
        self.process = subprocess.Popen(
            [qemu, "-machine", machine, "-display", "none", "-nic", "none", "-icount", icount, *extra,
             "-chardev", f"socket,id=door,fd={door.fileno()}", "-qtest", "chardev:door", "-qtest-log", "none",
             "-drive", f"file={self.flash},if=mtd,format=raw", "-chardev", f"file,id=log,path={self.log}",
             "-serial", "chardev:log", "-chardev", f"socket,id=mon,fd={theirs.fileno()}", "-mon", "chardev=mon"],
            stdin=subprocess.DEVNULL, stdout=self.output, stderr=subprocess.STDOUT, pass_fds=[theirs.fileno(), door.fileno()])
        theirs.close()
        door.close()
        ours_too.settimeout(20)
        self.chip = ours_too.makefile("rw")
        ours_too.close()  # the file keeps it open
        try:
            self.answer()
        except OSError:
            self.end()
            raise

    def answer(self):
        got = b""
        while not got.endswith(b"(qemu) "):
            some = self.monitor.recv(65536)
            if not some:
                raise OSError(f"the emulator is gone: {self.complaint()}")
            got += some

    def ask(self, line):
        self.monitor.sendall(line.encode() + b"\n")
        self.answer()

    def complaint(self):
        """What the emulator itself printed."""
        self.output.seek(0)
        return self.output.read().strip()

    def key(self, name, down):
        self.ask(f"qom-set {self.keys} {name} {'true' if down else 'false'}")

    def ticks(self):
        # Bit 31 latches the counter.
        self.qtest("writel 0x6000800c 0x80000000")
        return self.qtest("readl 0x60008010") | self.qtest("readl 0x60008014") << 32

    def qtest(self, line):
        self.chip.write(line + "\n")
        self.chip.flush()
        answer = self.chip.readline().split()
        if not answer:
            raise OSError(f"the emulator is gone: {self.complaint()}")
        return int(answer[1], 16) if len(answer) > 1 else 0

    def wait(self, seconds, patience=5):
        """Until so many seconds have passed on the reader's clock. Gives how many it were. It ends early if that clock
        stands still for as long as `patience` on the computer's, as it may in a deep sleep. A reset does not set it back."""
        began = now = self.ticks()
        moved = time.monotonic()
        while now < began + seconds * TICKS and time.monotonic() - moved < patience:
            time.sleep(0.002)
            last, now = now, self.ticks()
            if now != last:
                moved = time.monotonic()
        return (now - began) / TICKS

    def hold(self, name, seconds):
        """Presses a key for so long on the reader's clock."""
        self.key(name, True)
        self.note(f"{name} was down", self.wait(seconds), seconds)
        self.key(name, False)

    def press(self, name):
        self.note(f"the wait before {name} was", self.wait(0.2), 0.2)  # until the last key is up for the menu too
        self.hold(name, 0.1)

    def finger(self, where):
        """Puts a finger at "x,y", held upright, and leaves it there. "up" lifts it."""
        self.wait(0.05)  # so that the menu sees each of two moves
        self.ask(f"qom-set /machine/gt911 touch {where}")

    def note(self, what, passed, asked):
        """No failure by itself: a press that puts the reader to sleep ends so too."""
        if passed < asked:
            self.short.append(f"{what} {passed:.3f} s of {asked}, then the clock stood still")

    def picture(self):
        path = self.base.with_suffix(".ppm")
        self.ask(f"screendump {path} panel")
        for _ in range(50):
            if path.exists() and (got := read_ppm(path)):
                return got
            time.sleep(0.05)
        return None

    def text(self):
        return self.log.read_text(errors="replace")

    def said(self):
        return said(self.text())

    def end(self):
        self.process.kill()
        self.process.wait()
        self.monitor.close()
        self.chip.close()
        self.output.close()
        if self.short:
            with self.log.open("a") as log:
                log.write("\n" + "".join(f"script: {line}\n" for line in self.short))

    def no_end(self):
        """For a run whose time is over. Once in some thousand runs the emulator stands still, and goes on when it is asked
        something. So this notes where the reader's clock was, and what came after the asking. The run has failed all the same."""
        if self.process.poll() is not None:
            return
        before = len(self.said())
        try:
            first = self.ticks() / TICKS
            time.sleep(1)
            second = self.ticks() / TICKS
            clock = f"the reader's clock was at {first:.2f} s, a second later at {second:.2f} s"
        except OSError as error:  # also when no answer comes in the time that the socket has
            clock = f"the emulator did not tell the reader's clock: {error}"
        self.short.append(f"no end in time: {clock}, and {len(self.said()) - before} more lines came")

    def why(self, wrong):
        """What went wrong, with each press that was shorter than asked."""
        return "; ".join([wrong, *self.short]) if wrong else wrong


class WithClock(Emulator):
    """It runs no faster than a reader's, for what a person does with it."""

    def __init__(self, qemu, folder, name, machine, content, extra=()):
        super().__init__(qemu, folder, name, machine, content, extra, icount="shift=0,sleep=on")


def keep_log(folder, name, text):
    """Gives the file that it is in."""
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / (file_name(name) + ".log")
    path.write_text(text)
    return path
