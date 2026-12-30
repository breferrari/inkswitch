"""Asks an ESP32-S3 reader in download mode which parts are on its sensor bus: the X4C has a motion sensor there, and the X4 Pro a touch chip.

It is for a reader whose owner says that it is one of these two. On any other it drives the two pins of the bus, open drain, and stops when
the clock or the gauge is silent.

It writes registers of the chip and nothing else. Each command goes through `allowed`, which knows no write and no erase of the flash,
and no register but those named here. python tests/chip/which_model.py <port> [--socket]"""
import struct, sys, time
from esptool.cmds import detect_chip
from esptool.targets.esp32s3 import ESP32S3ROM

SDA, SCL = 39, 38
I2C, GPIO, MUX, SYSTEM = 0x60013000, 0x60004000, 0x60009000, 0x600C0000
CTR, FIFO_CONF, DATA, RAW, CLEAR, CMD = (I2C + at for at in (0x04, 0x18, 0x1C, 0x20, 0x24, 0x58))
CLOCK, RESET = SYSTEM + 0x18, SYSTEM + 0x20  # bit 7 of both is this controller
mux, pin, out = (lambda n: MUX + 4 + 4 * n), (lambda n: GPIO + 0x74 + 4 * n), (lambda n: GPIO + 0x554 + 4 * n)
into = lambda signal: GPIO + 0x154 + 4 * signal
HIGH, LOW, ON, OFF = GPIO + 0x08, GPIO + 0x0C, GPIO + 0x24, GPIO + 0x28  # sets or clears an output, lets a pin drive or not: pins 0 to 31
RAIL = 1  # of the parts, on when high, on both models by Free-Ink's SDK
TOUCH = 2  # power of the touch chip, on when low. On the X4C it is a key to ground, so low does no harm there either
OURS = {CTR, FIFO_CONF, DATA, CLEAR, CLOCK, RESET, HIGH, LOW, ON, OFF} | {f(n) for f in (mux, out) for n in (RAIL, TOUCH)} | {I2C + at for at in (0, 0x0C, 0x30, 0x34, 0x38, 0x40, 0x44, 0x48, 0x4C, 0x54)}
OURS |= {CMD + 4 * i for i in range(8)} | {f(n) for f in (mux, pin, out) for n in (SDA, SCL)} | {into(89), into(90)}
OF_ESPTOOL = {getattr(ESP32S3ROM, "RTC_CNTL_" + n + "_REG") for n in ("WDTWPROTECT", "WDTCONFIG0", "WDTCONFIG1", "SWD_WPROTECT", "SWD_CONF", "OPTION1")}
SYNC, WRITE, READ, SECURITY = 0x08, 0x09, 0x0A, 0x14
real = ESP32S3ROM.command

def allowed(self, op=None, data=b"", *rest, **more):
    if op == WRITE:
        for i in range(0, len(data), 16):
            at, value = struct.unpack_from("<II", data, i)
            if at not in OURS | OF_ESPTOOL: raise SystemExit(f"refused: a write to {at:#x}")
            if at in (HIGH, LOW, ON, OFF) and value & ~(1 << RAIL | 1 << TOUCH): raise SystemExit("refused: another pin")
    elif op not in (None, SYNC, READ, SECURITY): raise SystemExit(f"refused: command {op:#x}")
    return real(self, op, data, *rest, **more)

ESP32S3ROM.command = allowed

class Bus:
    START, WR, RD, STOP = 6, 1, 3, 2

    def __init__(self, chip):
        self.chip, w, r = chip, chip.write_reg, chip.read_reg
        w(CLOCK, r(CLOCK) | 1 << 7); w(RESET, r(RESET) | 1 << 7); w(RESET, r(RESET) & ~(1 << 7))
        for n, signal in ((SCL, 89), (SDA, 90)):
            w(pin(n), 1 << 2)  # open drain: it only ever pulls down
            w(mux(n), 1 << 12 | 1 << 9 | 1 << 8 | 2 << 10)  # a GPIO, readable, with the chip's weak pull-up
            w(out(n), signal); w(into(signal), n | 1 << 7)
        w(I2C + 0x54, 1 << 21)  # the crystal, 40 MHz
        for at, value in ((0, 199), (0x38, 180), (0x40, 200), (0x44, 200), (0x48, 200), (0x4C, 200), (0x30, 50), (0x34, 100), (0x0C, 1 << 5 | 20)): w(I2C + at, value)
        w(CTR, 1 << 8 | 1 << 4 | 3)

    def run(self, sent, *commands):
        w, r = self.chip.write_reg, self.chip.read_reg
        w(FIFO_CONF, 3 << 12); w(FIFO_CONF, 0); w(CLEAR, 0x3FFFF)
        for byte in sent: w(DATA, byte)
        for i, (op, length, extra) in enumerate(commands): w(CMD + 4 * i, op << 11 | extra << 8 | length)
        w(CTR, 1 << 11 | 1 << 8 | 1 << 4 | 3); w(CTR, 1 << 8 | 1 << 5 | 1 << 4 | 3)
        for _ in range(20):
            raw = r(RAW)
            if raw & (1 << 7 | 1 << 10 | 1 << 8 | 1 << 5): break
        return "answers" if raw & 1 << 7 and not raw & (1 << 10 | 1 << 8 | 1 << 5) else "silent" if raw & 1 << 10 else f"no end ({raw:#x})"

    def there(self, address):
        return self.run([address << 1], (self.START, 0, 0), (self.WR, 1, 1), (self.STOP, 0, 0))

    def read(self, address, register, n):
        got = self.run([address << 1, *register, address << 1 | 1], (self.START, 0, 0), (self.WR, 1 + len(register), 1), (self.START, 0, 0), (self.WR, 1, 1),
                       *([(self.RD, n - 1, 0)] if n > 1 else []), (self.RD, 1, 4), (self.STOP, 0, 0))
        return bytes(self.chip.read_reg(DATA) & 0xFF for _ in range(n)) if got == "answers" else None

socket = "--socket" in sys.argv
chip = detect_chip(sys.argv[1], connect_mode="no-reset" if socket else "default-reset")
assert isinstance(chip, ESP32S3ROM), "another chip"
began = time.time()

def drive(pin, high, why):
    print(f"  now GPIO{pin} goes {'high' if high else 'low'}: {why}", flush=True)
    chip.write_reg(HIGH if high else LOW, 1 << pin); chip.write_reg(out(pin), 256); chip.write_reg(mux(pin), 1 << 12 | 1 << 9 | 1 << 10); chip.write_reg(ON, 1 << pin)
    time.sleep(0.3)

def sensor():
    who = bus.read(0x6B, [0], 1)
    print(f"  motion sensor 0x6B: {who.hex() if who else 'silent'}")
    return who == b"\x05"

def verdict():
    shared = {name: bus.there(at) for name, at in (("clock 0x51", 0x51), ("battery gauge 0x63", 0x63))}
    print(" ", ", ".join(f"{name}: {what}" for name, what in shared.items()))
    if set(shared.values()) != {"answers"}: return "neither an X4C nor an X4 Pro, or their bus has no power. No power pin was touched"
    if sensor(): return "of these two the X4C, by its motion sensor"
    drive(RAIL, True, "power of the parts. The screen may flash"); print("  with the rail of the parts on:")
    if sensor(): return "of these two the X4C, by its motion sensor"
    drive(TOUCH, False, "power of the touch chip")
    name = bus.read(0x5D, [0x81, 0x40], 4) or bus.read(0x14, [0x81, 0x40], 4)
    print(f"  touch chip, with its power on: {name or 'silent'}")
    return "of these two the X4 Pro, by its touch chip" if name and name.startswith(b"911") else "not told apart"

try:
    bus = Bus(chip)
    print("=>", verdict(), f"({time.time() - began:.1f} s)")
finally:
    try:
        chip.write_reg(OFF, 1 << RAIL | 1 << TOUCH)
        if not socket: chip.hard_reset()
    except BaseException as why:
        print(f"The reset did not go through: {why!r}. Press Reset, or turn the power off and on. That ends all of it. Nothing in the flash was changed.")
