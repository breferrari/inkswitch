#!/usr/bin/env python3
"""A USB serial port in software, so that a browser on Linux can open an emulated chip as it opens a reader.

It is a CDC ACM device with the ids of the ESP32-S3's own port, 303a:1001, handed to the kernel's vhci-hcd through a socket, as
usbip does. Its bytes go to and from a TCP socket, behind which QEMU has the chip's serial port. It says when the browser sets the
speed or the two reset lines, and does not act on them: the emulated chip has to be in download mode already.

    modprobe vhci-hcd cdc-acm && usb_port.py <host> <port> [bytes a second, 0 for no limit]      as root, on a machine for tests

A line on stdin, "gone", takes the device out, as a cable that is pulled. "back" puts it in again."""
import collections, os, select, socket, struct, sys, threading, time

HOST, PORT, RATE = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 0
VHCI = "/sys/devices/platform/vhci_hcd.0"
DEVICE = struct.pack("<BBHBBBBHHHBBBB", 18, 1, 0x0200, 0xEF, 2, 1, 64, 0x303A, 0x1001, 0x0101, 1, 2, 3, 1)
IAD = bytes([8, 11, 0, 2, 2, 2, 0, 0])
CONTROL = bytes([9, 4, 0, 0, 1, 2, 2, 0, 0]) + bytes([5, 36, 0, 0x10, 1, 5, 36, 1, 0, 1, 4, 36, 2, 2, 5, 36, 6, 0, 1])
DATA = bytes([9, 4, 1, 0, 2, 10, 0, 0, 0])
def end(address, kind, size, interval): return struct.pack("<BBBBHB", 7, 5, address, kind, size, interval)
BODY = IAD + CONTROL + end(0x82, 3, 64, 10) + DATA + end(0x01, 2, 64, 0) + end(0x81, 2, 64, 0)
CONFIG = struct.pack("<BBHBBBBB", 9, 2, 9 + len(BODY), 2, 1, 0, 0xC0, 250) + BODY
NAMES = ["", "Espressif", "USB JTAG/serial debug unit", "00:00:00:00:00:01"]
CODING = bytearray(struct.pack("<IBBB", 115200, 0, 0, 8))

def log(*words): print(f"{time.monotonic():.3f}", *words, flush=True)

class Device:
    def __init__(self):
        self.chip = socket.create_connection((HOST, PORT)); self.chip.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        self.kernel, theirs = socket.socketpair()
        taken = [line.split() for line in open(f"{VHCI}/status").read().splitlines()[1:]]
        port = next(int(line[1]) for line in taken if line[0] == "hs" and line[2] == "004")
        with open(f"{VHCI}/attach", "w") as f: f.write(f"{port} {theirs.fileno()} {0x10001} 2")  # 2: full speed, as the chip
        theirs.close()
        self.port, self.asked, self.waiting, self.off = port, collections.deque(), bytearray(), False
        self.inbox, self.sent, self.began = b"", 0, time.monotonic()
        self.most = 0
        log("in, at port", port)

    def answer(self, seq, data=b"", status=0, length=None):
        self.kernel.sendall(struct.pack(">IIIIIiIIII", 3, seq, 0, 0, 0, status, len(data) if length is None else length, 0, 0, 0) + bytes(8) + data)

    def control(self, seq, setup, data):
        kind, request, value, index, length = struct.unpack("<BBHHH", setup)
        reply = b""
        if (kind, request) == (0x80, 6):
            what, which = value >> 8, value & 255
            if what == 1: reply = DEVICE
            elif what == 2: reply = CONFIG
            elif what == 3 and which < len(NAMES):
                reply = b"\x04\x03\x09\x04" if which == 0 else bytes([2 + 2 * len(NAMES[which]), 3]) + NAMES[which].encode("utf-16-le")
            else: return self.answer(seq, status=-32)
        elif (kind, request) == (0x80, 0): reply = b"\x01\x00"
        elif (kind, request) == (0x81, 0): reply = b"\x00\x00"
        elif (kind, request) == (0xA1, 0x21): reply = bytes(CODING)
        elif (kind, request) == (0x21, 0x20): CODING[:] = data[:7]; log("speed", struct.unpack("<I", data[:4])[0])
        elif (kind, request) == (0x21, 0x22): log("DTR", value & 1, "RTS", value >> 1 & 1)
        elif kind & 0x80: return self.answer(seq, status=-32)
        self.answer(seq, reply[:length], length=None if kind & 0x80 else len(data))

    def from_kernel(self):
        self.inbox += self.kernel.recv(1 << 20)
        while len(self.inbox) >= 48:
            command, seq, _, into, point = struct.unpack(">IIIII", self.inbox[:20])
            if command == 2:  # UNLINK
                victim = struct.unpack(">I", self.inbox[20:24])[0]; self.inbox = self.inbox[48:]
                found = [a for a in self.asked if a[0] == victim]
                for a in found: self.asked.remove(a)
                self.kernel.sendall(struct.pack(">IIIIIi", 4, seq, 0, 0, 0, -104 if found else 0) + bytes(24)); continue
            length = struct.unpack(">i", self.inbox[24:28])[0]
            out = length if not into else 0
            if len(self.inbox) < 48 + out: return
            setup, data = self.inbox[40:48], self.inbox[48:48 + out]; self.inbox = self.inbox[48 + out:]
            if point == 0: self.control(seq, setup, data)
            elif point == 1 and not into: self.chip.sendall(data); self.answer(seq, length=len(data))
            elif point == 1: self.asked.append((seq, length))
            # The interrupt end point never has news, so its request stays open.

    def to_kernel(self):
        while self.asked and self.waiting:
            if RATE and self.sent > (time.monotonic() - self.began) * RATE: return
            seq, length = self.asked.popleft()
            some = bytes(self.waiting[:length]); del self.waiting[:length]
            self.sent += len(some); self.answer(seq, some)

    def run(self):
        while not self.off:
            read = [self.kernel] + ([self.chip] if len(self.waiting) < 4096 else [])  # the chip waits when nobody takes its bytes
            ready, _, _ = select.select(read, [], [], 0.0005 if self.waiting and RATE else 0.05)
            if self.kernel in ready: self.from_kernel()
            if self.chip in ready:
                some = self.chip.recv(65536)
                if not some: log("the chip is gone"); break
                self.waiting += some
            if not self.waiting and RATE: self.sent, self.began = 0, time.monotonic()
            self.to_kernel()
        with open(f"{VHCI}/detach", "w") as f: f.write(str(self.port))
        self.kernel.close(); self.chip.close(); log("out")

def watch():
    for line in sys.stdin:
        word = line.strip()
        if word == "gone": now[0].off = True
        if word == "back": again.set()
now, again = [None], threading.Event()
threading.Thread(target=watch, daemon=True).start()
while True:
    try: now[0] = Device()
    except (ConnectionError, OSError) as error: log("no chip:", error); time.sleep(0.5); continue
    try: now[0].run()
    except Exception as error: log("broke:", repr(error))
    if now[0].off: again.wait(); again.clear()
