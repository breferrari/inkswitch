// Talks to a reader over a serial port of the browser: what the rules ask to know, the flash, and a restart. It is the only file that
// has the port, and each command goes through guard.js. Whoever makes a Reader gives it the library, with its md5.
import { COMMAND, SUPER, WATCHDOG, guard } from "./guard.js";

const PIECE = 0x40000; // the library copies all it has received at each packet, so a read is cut into pieces
const TRIES = 3;
const PATIENCE = 5000; // ms without a packet
// Never another one: it means nothing on the chip's own USB port, and the library may open the port again for it, which can reset the reader.
const RATE = 115200;

export const hex = bytes => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");

/** The connected chip is not one that this file knows. Nothing was written to it, not even to a register. */
export class OtherChip extends Error {}

export class Reader {
  #loader; #transport; #way; #library; #known = false; #isOpen = true; #failures = [];

  /** `way` is "small" for packets of 256 bytes, one at a time, or "library" for its own read: Chrome on macOS lost bytes of that one. */
  constructor(library, port, { way = "small", reset = "default_reset", log = () => {}, gate = null } = {}) {
    const terminal = { clean() {}, writeLine: log, write: log };
    this.#transport = new library.Transport(port);
    this.#transport.trace = () => {};
    this.#loader = guard(new library.ESPLoader({ transport: this.#transport, baudrate: RATE, romBaudrate: RATE, terminal }), gate);
    this.#library = library;
    this.#loader.FLASH_READ_TIMEOUT = PATIENCE;
    this.#way = way;
    this.reset = reset;
  }

  get failures() { return this.#failures; }

  async connect() {
    await this.detect();
    await this.startStub();
  }

  /** Until this comes back, nothing was written to the chip, not even to a register: it may be another one. */
  async detect() {
    try {
      await this.#loader.detectChip(this.reset);
    } catch (error) {
      throw error instanceof this.#library.UnexpectedChipIdError ? new OtherChip("its chip is one that the page does not know") : error;
    }
    if (this.#loader.chip.CHIP_NAME !== "ESP32-S3") throw new OtherChip(`its chip is an ${this.#loader.chip.CHIP_NAME}`);
    this.#known = true;
    try {
      await this.#quietWatchdogs();
    } catch (error) {
      // A chip in secure download mode refuses this, and still says what is locked. Nothing long is read from it.
      if (!this.refused(error)) throw error;
    }
  }

  /**
   * The stub reads the flash. It lies in the chip's memory and is gone with the next start. The library waits a moment for its first word, and a chip that is late then
   * gets a second try from the beginning. `slow()` hears of that. The late word goes with the port, which is opened anew.
   */
  async startStub(slow = () => {}) {
    try {
      return await this.#runStub();
    } catch (error) {
      if (this.refused(error)) throw error;
    }
    slow();
    await this.#transport.disconnect();
    await this.detect();
    await this.#runStub();
  }

  async #runStub() {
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
    await this.#register(SUPER.config, (await this.word(SUPER.config) | SUPER.feedsItself) >>> 0);
    await this.#register(SUPER.lock, 0);
  }

  #register(address, value) { return this.#loader.writeReg(address, value); }

  /** Whether the chip itself said no, as a locked one does. */
  refused(error) { return error instanceof this.#library.UnsupportedCommandError || (error instanceof this.#library.ESPError && /with status/.test(error.message)); }

  /** The chip's flags, fuse counter and number, in 20 bytes. */
  securityInfo() { return this.#loader.checkCommand("get security info", COMMAND.securityInfo, new Uint8Array(0), 0, 20, PATIENCE); }

  /** A word of the chip's memory or fuses. */
  word(address) { return this.#loader.word(address, PATIENCE); }

  flashId() { return this.#loader.flashId(); }

  /** The bytes from `from` on, each piece compared with the MD5 that the chip gives for what it sent. */
  async read(size, progress = () => {}, from = 0) {
    const all = new Uint8Array(size);
    for (let done = 0; done < size; done += PIECE) {
      const at = from + done, length = Math.min(PIECE, size - done);
      for (let attempt = 1; ; attempt++) {
        try {
          all.set(this.#way === "small" ? await this.#readSmall(at, length) : await this.#loader.readFlash(at, length), done);
          break;
        } catch (error) {
          this.#failures.push(`0x${at.toString(16)}, try ${attempt}: ${error.message}`);
          if (attempt === TRIES) {
            await this.#recover().catch(() => {}); // else the stub waits on, and takes no restart
            throw error;
          }
          await this.#recover();
        }
      }
      progress(done + length, size);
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
    const told = hex(await this.#transport.read(PATIENCE)), found = hex(this.#library.md5(piece));
    if (told !== found) throw new Error(`the chip sent ${told}, and ${found} arrived`);
    return piece;
  }

  /** Lets pass what the chip still sends, such as the answer to a command that the page gave up. */
  settle() { return this.#transport.drainInput(500, PATIENCE); }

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

  /** Whether the port may still be in use. */
  get isOpen() { return this.#isOpen; }

  close() {
    this.#isOpen = false;
    return this.#transport.disconnect();
  }

  /** Restarts the reader if it is known to be of this chip, and lets go of the port. Gives whether the reader took the restart. */
  async leave() {
    const told = this.#known && (await this.restart().then(() => true, () => false));
    await this.close().catch(() => {}); // the restart takes the port away
    return told;
  }
}
