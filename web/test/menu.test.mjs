// The drawn boot menu does what the menu app does.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Menu } from "../page/menu.js";

const menu = () => new Menu([{ name: "one", version: "1" }, { name: "two", version: "2" }]);

test("either key goes to the other row and ends the countdown", () => {
  for (const key of ["Left", "Right"]) {
    const m = menu();
    assert.ok(m.counts);
    m.press(key);
    assert.deepEqual([m.marked, m.counts, m.state], [1, false, "menu"]);
    m.press(key);
    assert.equal(m.marked, 0);
  }
});

test("Power starts the marked row, and Reset brings the menu back with it as the last used", () => {
  const m = menu();
  m.press("Right");
  m.press("Power");
  assert.deepEqual([m.state, m.told], ["starting", "Starting two"]);
  m.press("Left"); // too late
  assert.equal(m.marked, 1);
  m.arrive();
  assert.deepEqual([m.state, m.told], ["started", "two started"]);
  m.press("Power");
  assert.equal(m.state, "started");
  m.press("Reset");
  assert.deepEqual([m.state, m.last, m.marked, m.counts], ["menu", 1, 1, true]);
});

test("a tap starts its row", () => {
  const m = menu();
  m.tap(1);
  assert.deepEqual([m.state, m.marked], ["starting", 1]);
});

test("Reset works at any time, marks the last used and counts again", () => {
  const m = menu();
  m.press("Right");
  m.press("Reset");
  assert.deepEqual([m.state, m.last, m.marked, m.counts], ["menu", 0, 0, true]);
  m.press("Right");
  m.press("Power");
  m.press("Reset"); // before the firmware has drawn anything
  assert.deepEqual([m.state, m.last, m.marked, m.counts], ["menu", 1, 1, true]);
  m.arrive();
  assert.equal(m.state, "menu");
});

test("a menu of one row stays on it, and starts it", () => {
  const m = new Menu([{ name: "one", version: "1" }]);
  m.press("Right");
  m.press("Left");
  assert.deepEqual([m.marked, m.counts, m.told], [0, false, "one is marked"]);
  m.press("Power");
  assert.equal(m.told, "Starting one");
});
