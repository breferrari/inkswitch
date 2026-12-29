// Decides which writes may go to the flash of the test. It touches no port. The page that only reads does not load it.
import { md5 } from "./node_modules/esptool-js/lib/md5.js";

export const FLASH = 0x1000000, SECTOR = 0x1000;
/** The mark is a whole sector in the middle of the settings, where no reader has such text. */
export const MARK_AT = 0xc000;
export const MARK = new Uint8Array(SECTOR).fill(0xff);
MARK.set(new TextEncoder().encode("inkswitch: the flash of a test, and not of a reader"));

const MARKED = Array.from(md5(MARK), byte => byte.toString(16).padStart(2, "0")).join("");
const BEGIN = 0x02, DATA = 0x03;
export const BLOCK = 0x4000; // the most that the stub takes

const refuse = why => { throw new Error(`refused: ${why}`); };

export class Gate {
  #ranges; #open = false; #begun = null;

  /** `ranges` are fixed here, before anything is sent. */
  constructor(ranges) {
    this.#ranges = ranges.map(({ at, size }) => ({ at, end: at + size })).sort((one, other) => one.at - other.at);
    if (!this.#ranges.length) refuse("no range");
    this.#ranges.forEach(({ at, end }, i) => {
      const name = `the range 0x${at.toString(16)} to 0x${end.toString(16)}`;
      if (!(at >= 0 && end > at && end <= FLASH) || at % SECTOR || end % SECTOR) refuse(`${name} is not of whole sectors in the flash`);
      if (at < MARK_AT + SECTOR && end > MARK_AT) refuse(`${name} holds the mark`);
      if (i && at < this.#ranges[i - 1].end) refuse(`${name} lies on another`);
    });
  }

  /** `told` is the MD5 that the chip itself gives for the sector at MARK_AT. */
  open(told) {
    if (told !== MARKED) refuse("this flash has no mark of a test");
    this.#open = true;
  }

  /** Whether this command is one of the two that write. Throws if it is, and may not pass. */
  check(code, data) {
    if (code !== BEGIN && code !== DATA) return false;
    if (!this.#open) refuse("the mark was not seen");
    const words = new DataView(data.buffer, data.byteOffset, data.byteLength);
    if (code === BEGIN) this.#begin(data.length, words); else this.#data(data.length, words);
    return true;
  }

  #begin(length, words) {
    this.#begun = null;
    if (length !== 16) refuse("a begin of an unknown form");
    const [size, count, block, at] = [0, 4, 8, 12].map(place => words.getUint32(place, true));
    if (!size || size % SECTOR || at % SECTOR || !block || block > BLOCK || count * block !== size) refuse("a write that is not of whole sectors and blocks");
    if (!this.#ranges.some(range => at >= range.at && at + size <= range.end)) refuse(`a write to 0x${at.toString(16)}, which was not announced`);
    this.#begun = { count, block, next: 0 };
  }

  #data(length, words) {
    const begun = this.#begun;
    if (!begun) refuse("a block without a begin");
    if (length !== 16 + begun.block || words.getUint32(0, true) !== begun.block) refuse("a block of another length");
    const sequence = words.getUint32(4, true);
    // The stub does not look at the number: it writes each block behind the last one, also one that is sent again.
    if (sequence >= begun.count || sequence !== begun.next) refuse("a block out of order");
    begun.next = sequence + 1;
  }
}
