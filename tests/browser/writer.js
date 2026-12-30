// Brings the flash of the test to a wanted state over a serial port of the browser. It connects as the reader does, and what it may write is up to gate.js.
import { md5 } from "./node_modules/esptool-js/lib/md5.js";
import { Gate, MARK_AT, SECTOR } from "./gate.js";
import { Reader, hex } from "./reader/reader.js";
import { put } from "./reader/writer.js";

const PIECE = 0x10000; // written, then compared

export class Writer {
  #parts; #gate; #reader; #written = [];

  /** `parts` are the bytes and where they go: `{ at, bytes }`, in the order in which they are written. */
  constructor(library, port, parts, options = {}) {
    this.#parts = parts.map(({ at, bytes }) => ({ at, bytes: Uint8Array.from(bytes) }));
    this.#gate = new Gate(this.#parts.map(({ at, bytes }) => ({ at, size: bytes.length })));
    this.#reader = new Reader({ ...library, md5 }, port, { ...options, gate: this.#gate });
  }

  /** Where a piece was written. The others were right already. */
  get written() { return this.#written; }

  async connect() {
    await this.#reader.connect();
    this.#gate.open(await this.#reader.md5(SECTOR, MARK_AT));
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
          await put(this.#reader, at + from, piece);
          const found = await this.#reader.md5(piece.length, at + from);
          if (found !== wanted) throw new Error(`0x${(at + from).toString(16)} has ${found} after the write, and not ${wanted}`);
        }
        progress(done += piece.length, all);
      }
    }
  }

  restart() { return this.#reader.restart(); }
  close() { return this.#reader.close(); }
}
