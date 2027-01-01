// What may follow from what the owner picked. No browser.
import assert from "node:assert/strict";
import { test } from "node:test";
import { mayConnect, nothing, withBrand, withModel } from "../page/steps.js";

const one = { brand: "B", name: "One", works: true }, two = { brand: "B", name: "Two", works: false }, alone = { brand: "C", name: "Alone", works: false };
const all = [one, two, alone];

test("only a model that works opens the way, and each can be picked to look at it", () => {
  assert.equal(mayConnect(nothing()), false);
  const brand = withBrand(all, "B");
  assert.deepEqual([brand.model, mayConnect(brand)], [null, false]);
  assert.equal(mayConnect(withModel(brand, one)), true);
  const later = withModel(brand, two);
  assert.deepEqual([later.model, mayConnect(later)], [two, false]);
  assert.equal(withModel(brand, alone).model, null);
});

test("another brand drops the model, and the only one of a brand is picked with it", () => {
  assert.equal(withBrand(all, "B").model, null);
  assert.deepEqual(withBrand(all, "C"), { brand: "C", model: alone });
});
