"""One emulated reader: starts it, presses its buttons, and reads its log and its screen. The other scripts here use it."""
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


class Emulator:
    def __init__(self, qemu, folder, name, machine, content, extra=(), icount="shift=0,sleep=off"):
        self.base = folder / file_name(name)
        self.keys = f"/machine/{machine.split(',')[0]}-keys"
        self.flash, self.log = self.base.with_suffix(".bin"), self.base.with_suffix(".log")
        self.flash.write_bytes(content)
        self.log.touch()
        ours, theirs = socket.socketpair()
        self.monitor = ours
        self.monitor.settimeout(20)
        self.output = self.base.with_suffix(".out").open("w+")
        self.process = subprocess.Popen(
            [qemu, "-machine", machine, "-display", "none", "-nic", "none", "-icount", icount, *extra,
             "-drive", f"file={self.flash},if=mtd,format=raw", "-chardev", f"file,id=log,path={self.log}",
             "-serial", "chardev:log", "-chardev", f"socket,id=mon,fd={theirs.fileno()}", "-mon", "chardev=mon"],
            stdin=subprocess.DEVNULL, stdout=self.output, stderr=subprocess.STDOUT, pass_fds=[theirs.fileno()])
        theirs.close()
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

    def press(self, name):
        time.sleep(0.15)  # until the last key is up for the menu too. The reader's clock runs several times as fast
        self.key(name, True)
        time.sleep(0.1)
        self.key(name, False)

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
        self.output.close()


def keep_log(folder, name, text):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / (file_name(name) + ".log")).write_text(text)
