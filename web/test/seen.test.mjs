// What a reader's flash is put together from, where a part of it was read before. No browser.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Seen } from "../reader/seen.js";

const FLASH = Uint8Array.from({ length: 100 }, (_, at) => at + 1);
/** A reader that says what it was asked for. */
const reader = () => {
  const asked = [];
  return { asked, read: async (size, progress, from) => (asked.push([from, size]), progress?.(size, size), FLASH.slice(from, from + size)) };
};
const seen = (...ranges) => {
  const all = new Seen();
  for (const [from, to] of ranges) all.keep(from, FLASH.slice(from, to));
  return all;
};

test("only what was not read before is asked for, whatever the order and however the parts overlap", async () => {
  for (const [ranges, gaps] of [
    [[], [[0, 100]]],
    [[[0, 100]], []],
    [[[40, 60], [10, 20]], [[0, 10], [20, 20], [60, 40]]],
    [[[10, 50], [20, 30], [40, 70], [70, 80]], [[0, 10], [80, 20]]],
    [[[0, 10], [90, 100]], [[10, 80]]],
  ]) {
    const one = reader(), all = seen(...ranges);
    assert.deepEqual(await all.whole(one, 100), FLASH);
    assert.deepEqual(one.asked, gaps);
  }
});

test("the progress is that of what is left to read, and comes to its end", async () => {
  const told = [];
  await seen([0, 50]).whole(reader(), 100, (done, all) => told.push([done, all]));
  assert.deepEqual(told, [[50, 50]]);
  await seen([10, 20], [50, 60]).whole(reader(), 100, (done, all) => told.push([done, all]));
  assert.deepEqual(told.slice(1), [[10, 80], [40, 80], [80, 80]]);
});

test("what was forgotten is read again", async () => {
  const one = reader(), all = seen([0, 50]);
  assert.equal(all.isEmpty, false);
  all.forget();
  assert.equal(all.isEmpty, true);
  await all.whole(one, 100);
  assert.deepEqual(one.asked, [[0, 100]]);
});
