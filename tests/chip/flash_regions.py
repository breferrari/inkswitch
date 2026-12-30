"""Asks an ESP32-S3 in download mode whether its flash regions and their lock do what the manual says.

It writes registers of the chip and nothing else. Each command to the chip goes through `allowed`, which knows no command that writes or
erases the flash and none for a fuse. python tests/chip/flash_regions.py <port> [--socket]"""
import struct, sys, time
from esptool.cmds import detect_chip
from esptool.targets.esp32s3 import ESP32S3ROM

BASE = 0x60026000
LOCK, ATTR, ADDR, SIZE = BASE + 0x20, BASE + 0x28, BASE + 0x38, BASE + 0x48  # the last three: one word for each of four regions
CTRL, WHERE = BASE + 0x88, BASE + 0x8C
OURS = {LOCK, CTRL, *(at + 4 * i for at in (ATTR, ADDR, SIZE) for i in range(4))}
# What esptool 5.7.0 writes by itself: the watchdogs at each connection over USB, and those and the forced download mode at a reset.
OF_ESPTOOL = {getattr(ESP32S3ROM, "RTC_CNTL_" + name + "_REG") for name in ("WDTWPROTECT", "WDTCONFIG0", "WDTCONFIG1", "SWD_WPROTECT", "SWD_CONF", "OPTION1")}
SYNC, WRITE, READ, ATTACH, PARAMS, MD5, SECURITY = 0x08, 0x09, 0x0A, 0x0D, 0x0B, 0x13, 0x14
FIRST, SECOND, END = 0x1, 0x7B, 0xF5  # the borders of the slots, in units of 64 KB
RW, READ_ONLY, SHUT = 0xFF, 0x7F, 0x3F  # bit 7: write through SPI1, bit 6: read through SPI1
real = ESP32S3ROM.command

def allowed(self, op=None, data=b"", *rest, **more):
    if op == WRITE:
        for i in range(0, len(data), 16):
            at = struct.unpack_from("<I", data, i)[0]
            if at not in OURS | OF_ESPTOOL: raise SystemExit(f"refused: a write to {at:#x}")
    elif op not in (None, SYNC, READ, ATTACH, PARAMS, MD5, SECURITY): raise SystemExit(f"refused: command {op:#x}")
    return real(self, op, data, *rest, **more)

ESP32S3ROM.command = allowed

def connect():
    chip = detect_chip(sys.argv[1], connect_mode="no-reset" if "--socket" in sys.argv else "default-reset")
    assert isinstance(chip, ESP32S3ROM), "another chip"
    chip.flash_spi_attach(0)
    return chip

def show(chip, title):
    words = [[chip.read_reg(at + 4 * i) for i in range(4)] for at in (ATTR, ADDR, SIZE)]
    print(f"{title}\n  lock {chip.read_reg(LOCK):#x}, reject {chip.read_reg(CTRL):#x} at {chip.read_reg(WHERE):#x}")
    for name, row in zip(("rights", "from", "size"), words): print(f"  {name:7}" + " ".join(f"{w:#10x}" for w in row), flush=True)
    return words

def sums(chip, title):
    out = []
    for name, unit in (("slot 1", FIRST), ("slot 2", SECOND)):
        try: out.append(chip.flash_md5sum(unit << 16, 0x10000))
        except Exception as error: out.append(f"no answer: {error}")
    return out

def compare(chip, title, was):
    now = sums(chip, title)
    print(title, *(f"  {n}: {'the same' if a == b else 'ANOTHER ANSWER' if len(b) == 32 else b}" for n, a, b in zip(("slot 1", "slot 2"), was, now)), sep="\n", flush=True)
    chip.write_reg(CTRL, 2); chip.write_reg(CTRL, 0)

def regions(chip, second):
    parts = [(0, SECOND, RW), (SECOND, END - SECOND, second), (END, 0x100 - END, RW), (0x100, 0, RW)]
    for i, (start, units, rights) in enumerate(parts):
        chip.write_reg(SIZE + 4 * i, units); chip.write_reg(ADDR + 4 * i, start << 16); chip.write_reg(ATTR + 4 * i, rights)

def steps(chip):
    before = show(chip, "1. As the chip starts")
    was = sums(chip, "")
    regions(chip, SHUT); show(chip, "2. Slot 2 shut for reading")
    now = sums(chip, "")
    print(f"  reject {chip.read_reg(CTRL):#x} at {chip.read_reg(WHERE):#x}")
    print("  slot 1:", "the same" if now[0] == was[0] else "ANOTHER", "| slot 2:", "the same, so the region does nothing" if now[1] == was[1] else "not read: the region works")
    regions(chip, READ_ONLY); show(chip, "3. Slot 2 open for reading, shut for writing")
    compare(chip, "   read again:", was)
    chip.write_reg(LOCK, 1); locked = show(chip, "4. Locked")
    for name, at, value in (("rights", ATTR + 4, RW), ("from", ADDR + 4, 0), ("size", SIZE + 4, 0), ("lock", LOCK, 0)):
        old = chip.read_reg(at); chip.write_reg(at, value); new = chip.read_reg(at)
        print(f"  {name}: {'HOLDS' if new == old else 'was changed'} ({old:#x}, asked for {value:#x}, now {new:#x})", flush=True)


LEFT = "The chip may still have a region shut or locked. The Reset button, or power off and on, clears that. Nothing in its flash was changed."
chip = connect()
over_usb = "--socket" not in sys.argv
try:
    steps(chip)
    if over_usb:
        # Over the chip's own USB this is a reset of the whole system by a watchdog. A firmware's own restart is another one, and is not tried here.
        chip.hard_reset(); chip._port.close(); time.sleep(2)
        chip = connect(); show(chip, "5. After a reset of the whole system, and not of the core alone")
        chip.hard_reset()
except BaseException as why:
    print(f"It ended early: {why!r}\n{LEFT}", flush=True)
    try:
        if over_usb: chip.hard_reset()
    except BaseException as again: print(f"The reset did not go through either: {again!r}. Press Reset.")
    raise SystemExit(1)
print("done. No write and no erase of the flash was sent.")
