// What the writing page may send, and when: `node --test tests/browser/gate_test.mjs`, after `npm ci --ignore-scripts` in that folder. No emulator.
import assert from "node:assert/strict";
import test from "node:test";
import * as library from "esptool-js";
import { guard } from "../../web/reader/guard.js";
import { md5 } from "./node_modules/esptool-js/lib/md5.js";
import { Gate, MARK, MARK_AT, SECTOR } from "./gate.js";

const RANGES = [{ at: 0, size: 0x8000 }, { at: 0x10000, size: 0x20000 }], BLOCK = 0x4000;
const sum = bytes => Buffer.from(md5(bytes)).toString("hex"), MARKED = sum(MARK);
const words = (...values) => { const data = new DataView(new ArrayBuffer(values.length * 4)); values.forEach((value, i) => data.setUint32(i * 4, value, true)); return new Uint8Array(data.buffer); };
const begin = (at, size, block = BLOCK, count = Math.ceil(size / block)) => [0x02, words(size, count, block, at)];
const block = (sequence, length = BLOCK, told = length) => [0x03, new Uint8Array([...words(told, sequence, 0, 0), ...new Uint8Array(length)])];

function gated(open = true) {
  const sent = [], gate = new Gate(RANGES);
  const transport = { getInfo: () => "", flushInput() {}, write: async bytes => sent.push(bytes[1]), read: async () => { throw new Error("no answer"); } };
  const loader = guard(new library.ESPLoader({ transport, baudrate: 115200, terminal: { clean() {}, writeLine() {}, write() {} } }), gate);
  if (open) gate.open(MARKED);
  return { sent, gate, send: ([code, data]) => loader.command(code, data, 0, false) };
}
function refused(sends, open) {
  const { sent, send } = gated(open), last = sends.pop();
  sends.forEach(send);
  const before = sent.length;
  assert.throws(() => send(last), /refused/);
  assert.equal(sent.length, before);
}

test("nothing is written before the mark was seen", () => { refused([begin(0, 0x8000)], false); refused([block(0)], false); });

test("only the chip's sum of the mark opens it", () => {
  const other = Uint8Array.from(MARK); other[100] ^= 1;
  for (const told of [undefined, "", sum(other), sum(new Uint8Array(SECTOR).fill(0xff)), MARKED.toUpperCase()]) {
    const gate = new Gate(RANGES);
    assert.throws(() => gate.open(told), /no mark/);
    assert.throws(() => gate.check(...begin(0, 0x8000)), /refused/);
  }
});

test("a write inside an announced range passes, block after block", () => {
  const { sent, send } = gated();
  [begin(0x10000, 0x20000), block(0), block(1), begin(0, 0x1000, 0x1000), block(0, 0x1000)].forEach(send);
  assert.deepEqual(sent, [2, 3, 3, 2, 3]);
});

test("a write that leaves its range is refused", () => {
  refused([begin(0x8000, 0x1000, 0x1000)]);
  refused([begin(0x4000, 0x8000)]);
  refused([begin(0x2f000, 0x2000, 0x1000)]);
  refused([begin(0, 0x30000)]);            // from one range over what lies between into the next
  refused([begin(0xfffff000, 0x2000, 0x1000)]);
});

test("a write of an unknown form is refused", () => {
  refused([begin(0x10800, 0x1000, 0x1000)]);
  refused([begin(0x10000, 0x800, 0x800)]);
  refused([begin(0x10000, 0)]);
  refused([begin(0x10000, 0x8000, BLOCK, 3)]); // more blocks than were announced
  refused([begin(0x10000, 0x8000, 0x8000)]);   // more than the stub takes
  refused([[0x02, words(0x4000, 1, BLOCK, 0x10000, 1)]]); // the fifth word asks the ROM for an encrypted write
  refused([[0x02, words(0x4000, 1, BLOCK)]]);
});

test("a block without its begin, out of order, too many or of another length is refused", () => {
  refused([block(0)]);
  refused([begin(0x10000, 0x8000), block(1)]);
  refused([begin(0x10000, 0x8000), block(0), block(0)]);
  refused([begin(0x10000, 0x8000), block(0), block(1), block(2)]);
  refused([begin(0x10000, 0x8000), block(0), block(1), block(0)]);
  refused([begin(0x10000, 0x8000), block(0, 0x1000)]);
  refused([begin(0x10000, 0x8000), block(0, BLOCK, 0x1000)]);
});

test("each other command that writes or erases stays refused", () => {
  for (const code of [0x04, 0x0b, 0x10, 0x11, 0x12, 0xd0, 0xd1, 0xd3, 0xd4, 0xd5]) refused([[code, new Uint8Array(16)]]);
});

test("a range on the mark, beyond the flash, off a sector or on another one is refused before anything", () => {
  for (const range of [{ at: MARK_AT, size: SECTOR }, { at: MARK_AT - SECTOR, size: 3 * SECTOR }, { at: 0xfff000, size: 2 * SECTOR }, { at: 0x100, size: SECTOR }, { at: 0, size: 100 }, { at: 0, size: 0 }, { at: -SECTOR, size: SECTOR }, { at: NaN, size: SECTOR }])
    assert.throws(() => new Gate([range]), /refused/, JSON.stringify(range));
  assert.throws(() => new Gate([{ at: 0, size: 0x2000 }, { at: 0x1000, size: 0x1000 }]), /refused/);
  assert.throws(() => new Gate([]), /refused/);
});

test("the ranges cannot change afterwards", () => {
  const ranges = [{ at: 0, size: SECTOR }], gate = new Gate(ranges);
  ranges[0].size = 0x100000; ranges.push({ at: 0x10000, size: SECTOR });
  gate.open(MARKED);
  assert.throws(() => gate.check(...begin(0x10000, SECTOR, SECTOR)), /refused/);
  assert.throws(() => gate.check(...begin(0, 2 * SECTOR, SECTOR)), /refused/);
});
