// The flash of the write test before and after, made from numbers alone, so that the page and whoever compares the file make the same.
import { FLASH, MARK, MARK_AT, SECTOR } from "./gate.js";

function numbers(seed, size) {
  const bytes = new Uint8Array(size);
  let state = seed;
  for (let i = 0; i < size; i++) { state ^= state << 13; state ^= state >>> 17; state ^= state << 5; bytes[i] = state; }
  return bytes;
}

/** The regions of the loader, the table, a firmware and the menu app, and the last sector. */
export const PARTS = [[0, 0x7000], [0x8000, SECTOR], [0x10000, 0x48000], [0xf50000, 0x11000], [FLASH - SECTOR, SECTOR]].map(([at, size], i) => {
  const bytes = numbers(i + 1, size);
  bytes.set([0xe9, 3, 0, 0x1f]); // the head of an image, which the library would change at 0x0
  return { at, bytes };
});

/** Without a byte that is erased, so a change beside a write is seen. */
export function before() {
  const flash = numbers(0x5eed, FLASH);
  flash.set(MARK, MARK_AT);
  return flash;
}

export function after() {
  const flash = before();
  for (const { at, bytes } of PARTS) flash.set(bytes, at);
  return flash;
}
