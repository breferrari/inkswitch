// What the owner can want in the two slots. No browser.
import assert from "node:assert/strict";
import { test } from "node:test";
import { OWN, Wanted } from "../page/board/state.js";

const whole = { whole: true, name: "one" }, other = { whole: true, name: "two" }, empty = { whole: false }, damaged = { whole: false, damaged: true }, bad = { whole: true, name: "bad", against: "menu" };
const file = {};
/** What may be changed in each box, and whether something is still missing. */
const says = (wanted) => [wanted.may(0), wanted.may(1), wanted.isShort];
const given = (wanted, ...all) => (all.forEach((i) => (wanted.pick(i, "A"), wanted.give(i, file))), wanted);

test("one that starts is replaced only while another one can", () => {
  const cases = [
    [[whole, other], [true, true, false]],
    [[whole, empty], [false, true, false]],
    [[empty, whole], [true, false, false]],
    [[whole, damaged], [false, true, false]],
    [[damaged, empty], [true, true, false]],
    [[bad, empty], [true, true, true]],
    [[whole, bad], [false, true, true]],
    [[bad, bad], [true, true, true]],
  ];
  for (const [slots, wants] of cases) assert.deepEqual(says(new Wanted(slots)), wants, JSON.stringify(slots));
  assert.equal(given(new Wanted([whole, empty]), 1).may(0), true, "once a second one is picked");
});

test("one that cannot stay needs another in its place, and one beside it if there is none", () => {
  assert.equal(given(new Wanted([bad, empty]), 0).isShort, true);
  assert.equal(given(new Wanted([bad, empty]), 1).isShort, true);
  assert.equal(given(new Wanted([bad, empty]), 0, 1).isReady(null), true);
  assert.equal(given(new Wanted([whole, bad]), 1).isReady(null), true);
});

test("to leave one box as it is takes the other one along where it has to", () => {
  const both = given(new Wanted([whole, empty]), 1, 0);
  both.undo(1);
  assert.deepEqual(both.changed, []);
  const two = given(new Wanted([whole, other]), 0, 1);
  two.undo(1);
  assert.deepEqual(two.changed, [0]);
});

test("it is ready when each pick has its file and nothing stands against the names", () => {
  const wanted = new Wanted([whole, empty]);
  assert.equal(wanted.isReady(null), false);
  wanted.pick(1, "A");
  assert.deepEqual([wanted.lacks(1), wanted.isReady(null)], [true, false]);
  wanted.give(1, file);
  assert.deepEqual([wanted.isReady(null), wanted.isReady("same")], [true, false]);
  wanted.pick(1, "B");
  assert.equal(wanted.lacks(1), true, "another pick needs another file");
  wanted.giveAsOwn(1, file);
  assert.deepEqual([wanted.at(1).pick, wanted.lacks(1)], [OWN, false]);
});

test("another name alone is a change too, and the same name is none", () => {
  const wanted = new Wanted([whole, other]);
  wanted.rename(0, "one");
  assert.equal(wanted.isRenamed, false);
  wanted.rename(0, "Daily");
  assert.deepEqual([wanted.isRenamed, wanted.isReady(null), wanted.changed], [true, true, []]);
  assert.deepEqual(new Wanted([bad, empty]).filled, [], "one that cannot stay is not in the menu");
  assert.deepEqual(given(new Wanted([whole, bad]), 1).filled, [0, 1]);
});
