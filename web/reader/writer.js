// Writes to a reader's flash, as the rules ask for it. What may be written is up to gate.js, and what is right is what the chip says of
// its own flash, never that it took a block. Only the build that can write has this file.
import { BLOCK, SECTOR } from "./gate.js";
import { hex } from "./reader.js";

const PATIENCE = 30000; // ms: the begin may erase the whole range before it answers
const COMMAND = { begin: 0x02, data: 0x03 };

function words(...values) {
  const view = new DataView(new ArrayBuffer(values.length * 4));
  values.forEach((value, i) => view.setUint32(i * 4, value, true));
  return new Uint8Array(view.buffer);
}

/** Erases a range of whole sectors and writes it. The library's own write changes the header of an image at 0x0, so the bytes go out as they are, and not compressed. */
export async function put(reader, at, bytes) {
  const block = bytes.length % BLOCK ? SECTOR : BLOCK, count = bytes.length / block;
  await reader.send(`begin a write at 0x${at.toString(16)}`, COMMAND.begin, words(bytes.length, count, block, at), undefined, PATIENCE);
  for (let i = 0; i < count; i++) {
    const data = bytes.subarray(i * block, (i + 1) * block), packet = new Uint8Array(16 + block);
    packet.set(words(block, i, 0, 0));
    packet.set(data, 16);
    await reader.send(`write block ${i} at 0x${at.toString(16)}`, COMMAND.data, packet, data.reduce((sum, byte) => sum ^ byte, 0xef), PATIENCE);
  }
}

/** The same, until the chip's own sum of the range is right. */
async function putRight(reader, at, bytes, md5, tries) {
  const wanted = hex(md5(bytes));
  for (let left = tries - 1; ; left--) {
    try {
      await put(reader, at, bytes);
      if ((await reader.md5(bytes.length, at)) === wanted) return;
      throw new Error(`the flash doesn't hold what was written at 0x${at.toString(16)}`);
    } catch (error) {
      if (left <= 0) throw error;
      await reader.settle();
    }
  }
}

/**
 * Does what `work`, the object of the rules, asks for, and gives its end. `sources` has the bytes that it names, and what is not there it has itself. `gate` is the one behind
 * the reader's guard, and `tell` hears of each question before it is answered.
 */
export async function follow(work, { reader, gate, sources, md5, tell }) {
  const does = {
    word: async ({ offset }) => work.word(words(await reader.word(offset))),
    async ready() {
      const all = [...work.ranges()];
      gate.open(all.filter((_, i) => i % 2 === 0).map((at, i) => ({ at, size: all[2 * i + 1] })));
      work.done();
    },
    compare: async ({ offset, length }) => work.holds((await reader.md5(length, offset)) === hex(md5(work.bytes()))),
    read: async ({ offset, length }) => work.read(await reader.read(length, undefined, offset)),
    async write({ offset, length, source, tries }) {
      await putRight(reader, offset, sources[source]?.subarray(offset, offset + length) ?? work.bytes(), md5, tries);
      work.done();
    },
  };
  let failed = null; // why a question got no answer
  for (;;) {
    const { kind, offset, length, source, tries, number, of, done, all, state, why } = work.next();
    tell({ kind, number, of, done, all });
    if (["done", "stopped", "found"].includes(kind)) return { kind, state, why, failed };
    try {
      if (!does[kind]) throw new Error("the page doesn't know this question");
      await does[kind]({ offset, length, source, tries });
    } catch (error) {
      failed = error;
      work.failed(error.message);
    }
  }
}
