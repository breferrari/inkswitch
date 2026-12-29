// Brings the flash of the test to a wanted state over a serial port of the browser. It connects as the reader does, and what it may write is up to gate.js.
import { md5 } from "./node_modules/esptool-js/lib/md5.js";
import { BLOCK, Gate, MARK, MARK_AT, SECTOR } from "./gate.js";
import { Reader, hex } from "./reader.js";

const PIECE = 0x10000; // written, then compared
const PATIENCE = 30000; // ms: the begin may erase the whole piece before it answers
const COMMAND = { begin: 0x02, data: 0x03 };

function words(...values) {
  const view = new DataView(new ArrayBuffer(values.length * 4));
  values.forEach((value, i) => view.setUint32(i * 4, value, true));
  return new Uint8Array(view.buffer);
}

export class Writer {
  #parts; #gate; #reader; #written = [];

  /** `parts` are the bytes and where they go: `{ at, bytes }`, in the order in which they are written. */
  constructor(library, port, parts, options = {}) {
    this.#parts = parts.map(({ at, bytes }) => ({ at, bytes: Uint8Array.from(bytes) }));
    this.#gate = new Gate(this.#parts.map(({ at, bytes }) => ({ at, size: bytes.length })));
    this.#reader = new Reader(library, port, { ...options, gate: this.#gate });
  }

  /** Where a piece was written. The others were right already. */
  get written() { return this.#written; }

  async connect() {
    await this.#reader.connect();
    if (await this.#reader.md5(SECTOR, MARK_AT) !== hex(md5(MARK))) throw new Error("this flash has no mark of a test, so nothing is written");
    this.#gate.open();
  }

  /** Writes each piece that is not as wanted. After a cut the same call goes on: what counts is what the chip says of its flash. */
  async write(progress = () => {}) {
    const all = this.#parts.reduce((sum, { bytes }) => sum + bytes.length, 0);
    let done = 0;
    for (const { at, bytes } of this.#parts) {
      for (let from = 0; from < bytes.length; from += PIECE) {
        const piece = bytes.subarray(from, from + PIECE), wanted = hex(md5(piece));
        if (await this.#reader.md5(piece.length, at + from) !== wanted) {
          this.#written.push(at + from);
          await this.#piece(at + from, piece);
          const found = await this.#reader.md5(piece.length, at + from);
          if (found !== wanted) throw new Error(`0x${(at + from).toString(16)} has ${found} after the write, and not ${wanted}`);
        }
        progress(done += piece.length, all);
      }
    }
  }

  /** The library's own write changes the header of an image at 0x0, so the bytes go out as they are, and not compressed. */
  async #piece(at, bytes) {
    const block = bytes.length % BLOCK ? SECTOR : BLOCK, count = bytes.length / block;
    await this.#reader.send(`begin a write at 0x${at.toString(16)}`, COMMAND.begin, words(bytes.length, count, block, at), undefined, PATIENCE);
    for (let i = 0; i < count; i++) {
      const data = bytes.subarray(i * block, (i + 1) * block), packet = new Uint8Array(16 + block);
      packet.set(words(block, i, 0, 0)); packet.set(data, 16);
      await this.#reader.send(`write block ${i} at 0x${at.toString(16)}`, COMMAND.data, packet, data.reduce((sum, byte) => sum ^ byte, 0xef), PATIENCE);
    }
  }

  restart() { return this.#reader.restart(); }
  close() { return this.#reader.close(); }
}
