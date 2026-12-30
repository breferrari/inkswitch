// The gate of the page, for a flash of the test alone: it opens only for one that has the mark. The page that only reads does not load it.
import { md5 } from "./node_modules/esptool-js/lib/md5.js";
import { Gate as Closed, SECTOR, sectors } from "./reader/gate.js";

export { BLOCK, FLASH, SECTOR } from "./reader/gate.js";
/** The mark is a whole sector in the middle of the settings, where no reader has such text. */
export const MARK_AT = 0xc000;
export const MARK = new Uint8Array(SECTOR).fill(0xff);
MARK.set(new TextEncoder().encode("inkswitch: the flash of a test, and not of a reader"));

const MARKED = Array.from(md5(MARK), byte => byte.toString(16).padStart(2, "0")).join("");
const refuse = why => { throw new Error(`refused: ${why}`); };

export class Gate extends Closed {
  #ranges;

  /** `ranges` are fixed here, before anything is sent. */
  constructor(ranges) {
    super();
    this.#ranges = sectors(ranges).map(({ at, end }) => ({ at, size: end - at }));
    if (this.#ranges.some(({ at, size }) => at < MARK_AT + SECTOR && at + size > MARK_AT)) refuse("a range holds the mark");
  }

  /** `told` is the MD5 that the chip itself gives for the sector at MARK_AT. */
  open(told) {
    if (told !== MARKED) refuse("this flash has no mark of a test");
    super.open(this.#ranges);
  }
}
