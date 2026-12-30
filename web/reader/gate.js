// Decides which writes may go to a reader's flash, behind guard.js. It is closed until the owner said yes, opens once, and only the
// build that can write has it.
export const FLASH = 0x1000000; // the most that the stub reaches with its addresses of three bytes
export const SECTOR = 0x1000, BLOCK = 0x4000; // what is erased at once, and the most that the stub takes in one packet

const BEGIN = 0x02, DATA = 0x03;
const refuse = (why) => { throw new Error(`refused: ${why}`); };

/** The ranges as they are held, in their order. Throws if one is not of whole sectors in the flash, or lies on another. */
export function sectors(ranges) {
  const all = ranges.map(({ at, size }) => ({ at, end: at + size })).sort((one, other) => one.at - other.at);
  if (!all.length) refuse("no range");
  all.forEach(({ at, end }, i) => {
    const name = `the range 0x${at.toString(16)} to 0x${end.toString(16)}`;
    if (!(at >= 0 && end > at && end <= FLASH) || at % SECTOR || end % SECTOR) refuse(`${name} is not of whole sectors in the flash`);
    if (i && at < all[i - 1].end) refuse(`${name} lies on another`);
  });
  return all;
}

export class Gate {
  #ranges = null; #begun = null;

  /** `ranges` are those that the rules gave after the yes. They cannot change afterwards. */
  open(ranges) {
    if (this.#ranges) refuse("it was opened before");
    this.#ranges = sectors(ranges);
  }

  /** Whether this command is one of the two that write. Throws if it is, and may not pass. */
  check(code, data) {
    if (code !== BEGIN && code !== DATA) return false;
    if (!this.#ranges) refuse("no write was allowed");
    const words = new DataView(data.buffer, data.byteOffset, data.byteLength);
    if (code === BEGIN) this.#begin(data.length, words);
    else this.#data(data.length, words);
    return true;
  }

  #begin(length, words) {
    this.#begun = null;
    if (length !== 16) refuse("a begin of an unknown form");
    const [size, count, block, at] = [0, 4, 8, 12].map((place) => words.getUint32(place, true));
    if (!size || size % SECTOR || at % SECTOR || !block || block > BLOCK || count * block !== size) refuse("a write that is not of whole sectors and blocks");
    if (!this.#ranges.some((range) => at >= range.at && at + size <= range.end)) refuse(`a write to 0x${at.toString(16)}, which was not announced`);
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
