// What an owner can choose, and where each file goes. No browser.
import assert from "node:assert/strict";
import { test } from "node:test";
import { OWN, allowed, asOwn, into, isChosen, nothing, place, staying, withCard, withCount, withOut, withPick, withSecond, withVersion } from "../page/choice.js";

const whole = { whole: true, cannotStay: null }, empty = { whole: false, cannotStay: null }, undone = { whole: true, cannotStay: "it was undone" };

test("nothing is chosen beforehand, and each step waits for the one before", () => {
  for (const slots of [[whole, empty], [empty, whole], [whole, whole]]) {
    assert.equal(isChosen(nothing(), slots), false);
    assert.deepEqual(into(nothing(), slots), []);
    assert.equal(isChosen(withCount(nothing(), 1), slots), false);
  }
  const one = withCount(nothing(), 1);
  assert.deepEqual([into(one, [whole, empty]), into(one, [empty, whole]), into(one, [whole, whole])], [[1], [0], []]);
  assert.deepEqual(into(withOut(one, 1), [whole, whole]), [1]);
  assert.equal(isChosen(withPick(one, "A"), [whole, whole]), false, "which one goes is still open");
  assert.equal(isChosen(withPick(withOut(one, 0), "A"), [whole, whole]), true);
  assert.deepEqual(staying(withOut(one, 0), [whole, whole]), [1]);
  assert.deepEqual([staying(one, [whole, empty]), staying(one, [whole, whole]), staying(withCount(one, 2), [whole, whole])], [[0], [], []]);
});

test("one more pick replaces the only one, and does nothing when both are there", () => {
  const one = withPick(withPick(withCount(nothing(), 1), "A"), "B");
  assert.deepEqual(one.picks, ["B"]);
  const both = withPick(withPick(withCount(one, 2), "A"), "B");
  assert.deepEqual(withPick(both, "C").picks, ["A", "B"]);
  assert.deepEqual(withPick(both, "A").picks, ["B"]);
  assert.deepEqual(withCount(both, 1).picks, []);
});

test("a firmware is one card, and its version is chosen below it", () => {
  const A = ["A now", "A before", "A night"], one = withCard(withCount(nothing(), 1), A);
  assert.deepEqual(one.picks, ["A now"], "the first that can be taken");
  assert.deepEqual(withVersion(one, A, "A night").picks, ["A night"]);
  assert.deepEqual(withVersion(one, A, "A now").picks, ["A now"], "it stays picked");
  assert.deepEqual(withCard(withVersion(one, A, "A before"), A).picks, [], "the card puts it back");
  assert.deepEqual(withCard(one, ["B now"]).picks, ["B now"]);
  const two = withPick(withCard(withCount(nothing(), 2), A), "B now");
  assert.deepEqual(withVersion(two, A, "A before").picks, ["A before", "B now"], "the other pick and the order stay");
  assert.deepEqual(withSecond(two, A).picks, two.picks, "there is no room");
  const same = withSecond(withVersion(withCard(withCount(nothing(), 2), A), A, "A night"), A);
  assert.deepEqual(same.picks, ["A night", "A now"]);
  assert.deepEqual(withVersion(same, A, "A night").picks, ["A now"]);
  assert.deepEqual(withCard(same, A).picks, []);
});

test("what cannot stay leaves only the ways without it", () => {
  assert.deepEqual(allowed([whole, whole]), { both: true, one: true, out: [true, true] });
  assert.deepEqual(allowed([whole, undone]), { both: true, one: true, out: [false, true] });
  assert.deepEqual(allowed([undone, empty]), { both: false, one: false, out: [false, false] });
});

const file = (more = {}) => ({ whose: null, name: null, compare: () => "another", isAnother: () => false, isVersionOf: () => false, ...more });
const says = (of) => (pick) => of[pick];

test("a file goes where its checksum says, whatever else is open", () => {
  assert.deepEqual(place(["A", OWN[0]], new Map(), file({ whose: "A" })), { at: "A" });
  assert.deepEqual(place(["A", "B"], new Map([["A", {}]]), file({ whose: "A" })), { at: "A" }, "a newer one takes its place");
  assert.deepEqual(place(["A", OWN[0]], new Map(), file({ whose: "C" })), { at: OWN[0] });
  assert.deepEqual(place(["A"], new Map(), file({ whose: "C" })), { why: "not-chosen", instead: [] });
  const other = file({ whose: "A before", isVersionOf: (pick) => pick === "A" });
  assert.deepEqual(place(["A", "B"], new Map(), other), { why: "not-chosen", instead: ["A"] }, "another version of the one that was chosen");
  assert.deepEqual(place(["A", "A before"], new Map(), other), { at: "A before" });
});

test("a file that no checksum names is only taken where there is none to compare with", () => {
  assert.deepEqual(place(["A"], new Map(), file()), { why: "another", instead: ["A"] });
  assert.deepEqual(place(["A"], new Map(), file({ compare: says({ A: "no-answer" }) })), { why: "no-answer", instead: ["A"] });
  assert.deepEqual(place(["N"], new Map(), file({ compare: says({ N: "no-list" }) })), { at: "N" });
  assert.deepEqual(place(["A", "N"], new Map(), file({ compare: says({ A: "another", N: "no-list" }) })), { at: "N" });
  assert.deepEqual(place(["A"], new Map([["A", {}]]), file()), { why: "enough", instead: [] });
});

test("a file that calls itself another firmware does not take the place of one by itself", () => {
  const nightly = (more) => file({ compare: says({ N: "no-list", M: "no-list", A: "no-answer" }), isAnother: (pick) => pick === "N", ...more });
  assert.deepEqual(place(["N"], new Map(), nightly()), { why: "calls-itself", instead: ["N"] });
  assert.deepEqual(place(["N", "M"], new Map(), nightly()), { at: "M" });
  assert.deepEqual(place(["N", OWN[0]], new Map(), nightly()), { at: OWN[0] });
  assert.deepEqual(place(["N", "A"], new Map(), nightly()), { why: "no-answer", instead: ["N", "A"] }, "a list that comes can still say it");
  assert.deepEqual(place(["N"], new Map(), nightly({ whose: "N" })), { at: "N" }, "the checksum says more than the name");
});

test("where it could be two the owner is asked, unless it says itself", () => {
  const compare = says({ N: "no-list", M: "no-list" });
  assert.deepEqual(place(["N", "M"], new Map(), file({ compare })), { ask: ["N", "M"] });
  assert.deepEqual(place(["N", "M"], new Map(), file({ compare, name: "M" })), { at: "M" });
  assert.deepEqual(place(["N", OWN[0]], new Map(), file({ compare, name: "N" })), { ask: ["N", OWN[0]] }, "one's own build says the same name");
  assert.deepEqual(place(["N", "M"], new Map([["N", {}]]), file({ compare })), { at: "M" });
  assert.deepEqual(place(OWN, new Map(), file()), { at: OWN[0] }, "between two of one's own there is nothing to tell");
});

test("a firmware can become a file of one's own, and the other pick stays", () => {
  const both = withPick(withPick(withCount(nothing(), 2), OWN[0]), "A");
  assert.deepEqual(asOwn(both, "A"), { choice: { ...both, picks: [OWN[0], OWN[1]] }, own: OWN[1] });
});
