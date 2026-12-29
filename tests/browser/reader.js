// Reads the flash of a reader over a serial port of the browser, and restarts it. It cannot write the flash: each command
// goes through `guard`, which refuses all that this file does not need. The page and the test give it the library.
import { md5 } from "./node_modules/esptool-js/lib/md5.js";

const PIECE = 0x40000; // the library copies all it has received at each packet, so a read is cut into pieces
const TRIES = 3;
const PATIENCE = 5000; // ms without a packet
// Never another one: it means nothing on the chip's own USB port, and the library may open the port again for it, which can reset the reader.
const RATE = 115200;

const COMMAND = {
  memBegin: 0x05, memEnd: 0x06, memData: 0x07, // the stub, into the chip's memory
  sync: 0x08, writeRegister: 0x09, readRegister: 0x0a, spiAttach: 0x0d, md5: 0x13, securityInfo: 0x14, readFlash: 0xd2,
}

// ESP32-S3 technical reference manual, "Low-power Management": the RTC watchdog and the super watchdog.
const RTC = 0x60008000;
const WATCHDOG = { config: RTC + 0x98, timeout: RTC + 0x9c, lock: RTC + 0xb0, key: 0x50d83aa1 };
const SUPER = { config: RTC + 0xb4, lock: RTC + 0xb8, key: 0x8f1d312a, feedsItself: 0x80000000 };
const REGISTERS = new Set([WATCHDOG.config, WATCHDOG.timeout, WATCHDOG.lock, SUPER.config, SUPER.lock]);

/** Lets only those commands of the library through that read, start the stub, or set a watchdog. A `gate` may let some more pass, and the page that reads has none. */
export function guard(loader, gate = null) {
  const allowed = new Set(Object.values(COMMAND));
  const send = loader.command.bind(loader);
  loader.command = (code = null, data = new Uint8Array(0), ...rest) => {
    if (code !== null && !allowed.has(code) && !gate?.check(code, data)) throw new Error(`refused: command 0x${code.toString(16)}`);
    if (code === COMMAND.writeRegister) {
      // One command may hold several writes, of 16 bytes each.
      const words = new DataView(data.buffer, data.byteOffset, data.byteLength);
      if (data.length === 0 || data.length % 16) throw new Error("refused: a register write of an unknown form");
      for (let at = 0; at < data.length; at += 16) {
        const address = words.getUint32(at, true);
        if (!REGISTERS.has(address)) throw new Error(`refused: a write to 0x${address.toString(16)}`);
      }
    }
    return send(code, data, ...rest);
  };
  return loader;
}

export const hex = bytes => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");

export class Reader {
  #loader; #transport; #way; #failures = [];

  /** `way` is "library" for its own read, or "small" for packets of 256 bytes, one at a time. */
  constructor(library, port, { way = "library", reset = "default_reset", log = () => {}, gate = null } = {}) {
    const terminal = { clean() {}, writeLine: log, write: log };
    this.#transport = new library.Transport(port);
    this.#transport.trace = () => {};
    this.#loader = guard(new library.ESPLoader({ transport: this.#transport, baudrate: RATE, romBaudrate: RATE, terminal }), gate);
    this.#loader.FLASH_READ_TIMEOUT = PATIENCE;
    this.#way = way;
    this.reset = reset;
  }

  get failures() { return this.#failures; }

  async connect() {
    await this.#loader.detectChip(this.reset);
    if (this.#loader.chip.CHIP_NAME !== "ESP32-S3") throw new Error(`this is an ${this.#loader.chip.CHIP_NAME}`);
    await this.#quietWatchdogs();
    // To choose a stub, the library asks for the revision where the older ESP32 has it. The ESP32-S3 has nothing there.
    this.#loader.chip.getChipRevision = undefined;
    await this.#loader.runStub();
  }

  /** Nothing feeds them in download mode, and one would restart the chip in the middle of a read. */
  async #quietWatchdogs() {
    await this.#register(WATCHDOG.lock, WATCHDOG.key);
    await this.#register(WATCHDOG.config, 0);
    await this.#register(WATCHDOG.lock, 0);
    await this.#register(SUPER.lock, SUPER.key);
    await this.#register(SUPER.config, (await this.#loader.readReg(SUPER.config) | SUPER.feedsItself) >>> 0);
    await this.#register(SUPER.lock, 0);
  }

  #register(address, value) { return this.#loader.writeReg(address, value); }

  /** The bytes, each piece compared with the MD5 that the chip gives for what it sent. */
  async read(size, progress = () => {}) {
    const all = new Uint8Array(size);
    for (let at = 0; at < size; at += PIECE) {
      const length = Math.min(PIECE, size - at);
      for (let attempt = 1; ; attempt++) {
        try {
          all.set(this.#way === "small" ? await this.#readSmall(at, length) : await this.#loader.readFlash(at, length), at);
          break;
        } catch (error) {
          this.#failures.push(`0x${at.toString(16)}, try ${attempt}: ${error.message}`);
          if (attempt === TRIES) throw error;
          await this.#recover();
        }
      }
      progress(at + length, size);
    }
    return all;
  }

  /** After a lost byte the stub still waits to hear how much arrived, in 4 bytes. One of another length ends its read. */
  async #recover() {
    await this.#transport.write(new Uint8Array(1));
    await this.#transport.drainInput(500, PATIENCE);
  }

  /** The same command with packets of 256 bytes, and the next one sent only when the last has arrived. */
  async #readSmall(at, length) {
    const loader = this.#loader, words = new DataView(new ArrayBuffer(16));
    [at, length, 256, 1].forEach((word, i) => words.setUint32(i * 4, word, true));
    await loader.checkCommand("read flash", COMMAND.readFlash, new Uint8Array(words.buffer));
    const piece = new Uint8Array(length);
    for (let got = 0; got < length;) {
      const packet = await this.#transport.read(PATIENCE);
      if (packet.length !== Math.min(256, length - got)) throw new Error(`a packet of ${packet.length} bytes at ${got}`);
      piece.set(packet, got);
      got += packet.length;
      await this.#transport.write(loader._intToByteArray(got));
    }
    const told = hex(await this.#transport.read(PATIENCE)), found = hex(md5(piece));
    if (told !== found) throw new Error(`the chip sent ${told}, and ${found} arrived`);
    return piece;
  }

  /** What the chip itself reads in its flash, and not what came over the cable. */
  md5(size, at = 0) { return this.#loader.flashMd5sum(at, size); }

  /** One command, through the guard as all others. */
  send(name, code, data, checksum, patience = PATIENCE) { return this.#loader.checkCommand(name, code, data, checksum, 0, patience); }

  /** The watchdog restarts the chip. The library has only the reset that leaves this model standing: see ISW-79. */
  async restart() {
    await this.#register(WATCHDOG.lock, WATCHDOG.key);
    await this.#register(WATCHDOG.timeout, 2000);
    await this.#register(WATCHDOG.config, (1 << 31 | 5 << 28 | 1 << 8 | 2) >>> 0);
    await this.#register(WATCHDOG.lock, 0);
    await new Promise(done => setTimeout(done, 500));
  }

  close() { return this.#transport.disconnect(); }
}
