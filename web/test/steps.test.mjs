// What may follow from what the owner picked. No browser.
import assert from "node:assert/strict";
import { test } from "node:test";
import { UNSURE, answers, mayConnect, nothing, withAnswer, withBrand, withModel } from "../page/steps.js";

const one = { brand: "B", name: "One", works: true, questions: [{ model: "Two", text: "Which?" }] };
const two = { brand: "B", name: "Two", works: false, questions: [] };
const plain = { brand: "C", name: "Plain", works: true, questions: [] };

test("only the picked model as the answer opens the way", () => {
  assert.equal(mayConnect(nothing()), false);
  const picked = withModel(withBrand(nothing(), "B"), one);
  assert.equal(mayConnect(picked), false);
  assert.deepEqual(answers(one), ["One", "Two", UNSURE]);
  assert.deepEqual(answers(one).map((said) => mayConnect(withAnswer(picked, said))), [true, false, false]);
});

test("a model without a question needs no answer, and one that does not work cannot be picked", () => {
  assert.equal(mayConnect(withModel(withBrand(nothing(), "C"), plain)), true);
  assert.deepEqual(answers(plain), []);
  assert.equal(withModel(withBrand(nothing(), "B"), two).model, null);
  assert.equal(withModel(withBrand(nothing(), "B"), plain).model, null);
});

test("another choice drops the answer", () => {
  const said = withAnswer(withModel(withBrand(nothing(), "B"), one), "One");
  assert.equal(withModel(said, one).said, null);
  assert.deepEqual(withBrand(said, "B"), { brand: "B", model: null, said: null });
});
