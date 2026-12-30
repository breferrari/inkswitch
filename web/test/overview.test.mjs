// What the built page shows of the slots, for each state they can be in.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { harmless, opener, made } from "./opened.mjs";
import { described, holding, image } from "./made.mjs";

const UNDEFINED = 0xffffffff;
const pages = opener();
before(pages.begin);
after(pages.end);

const ONE = described("one", "1.0"), TWO = described("two", "2.0", 0xb000);
const slots = "[...document.querySelectorAll('.slot')].map((slot) => [...slot.children].map((part) => part.textContent))";

/** What stands in the two slots. */
async function shown(flash, more = {}) {
  const chip = made({ flash, ...more }), page = await pages.opened(chip, { releases: { "": [] } });
  assert.match(await page.end(), /This fits.*Nothing was written/);
  harmless(chip);
  return { page, slots: await page.run(slots) };
}

test("one firmware, two and none", async () => {
  const [one, two, none, nameless] = await Promise.all([[ONE, null], [ONE, TWO], [null, null], [image("x"), null]].map((both) => shown(holding(both))));
  assert.deepEqual(one.slots, [["First slot", "one", "1.0", "Your reader starts this one."], ["Second slot", "Empty", "Room for a firmware of up to 7.9 MB"]]);
  assert.deepEqual(two.slots[1], ["Second slot", "two", "2.0"]);
  assert.deepEqual(none.slots.map((slot) => slot[1]), ["Empty", "Empty"]);
  assert.match(nameless.slots[0].join(), /A firmware that doesn't say its name,It doesn't say its version/);
});

test("with inkswitch the menu is what begins on one", async () => {
  const [{ slots }, part] = await Promise.all(["whole", "part"].map((ours) => shown(holding([ONE, TWO], [[2, UNDEFINED]], ours))));
  assert.deepEqual(slots, [["First slot", "one", "1.0"], ["Second slot", "two", "2.0", "The boot menu begins on this one."]]);
  assert.deepEqual(part.slots[1], ["Second slot", "two", "2.0"], "with a part of it nobody knows what starts");
});

test("on trial, undone, damaged and not read are told apart", async () => {
  const cut = Buffer.from(TWO).fill(0xff, 0x5000);
  const states = [[ONE, TWO, 1], [ONE, TWO, 4], [ONE, cut, UNDEFINED]].map(([first, second, state]) => shown(holding([first, second], [[1, 2], [2, state]])));
  let asked = 0; // the check reads its header, and the last question for the slot is for all of it
  const unread = shown(holding([ONE, TWO]), { refuses: (op, data) => op === 0xd2 && data.readUInt32LE(0) >= 0x7f0000 && data.readUInt32LE(4) > 0x4000 && ++asked > 0 });
  const [trial, undone, damaged, silent] = (await Promise.all([...states, unread])).map(({ slots }) => slots);
  assert.match(trial[1].join(), /not said yet that it works\. The next start may bring the other firmware back.*The restart that this page asks for/);
  assert.doesNotMatch(trial.join(), /starts this one/);
  assert.match(undone[1].join(), /did not work, and the reader went back to the other firmware/);
  assert.match(undone[0].join(), /starts this one/);
  assert.deepEqual(damaged[1].slice(1, 2), ["A damaged firmware"]);
  assert.ok(asked > 0);
  assert.deepEqual(silent[1].slice(1, 2), ["Couldn't be read"]);
});

test("a name from the reader is text, and one that cannot be shown is none", async () => {
  const markup = "<img src=x onerror=did.bad=1>";
  const { page, slots } = await shown(holding([described(markup, "1"), described("Nothing\nwas written", "\x1b[2J")]));
  assert.equal(slots[0][1], markup);
  assert.equal(slots[1][1], "A firmware that doesn't say its name");
  assert.deepEqual(await page.run("[document.querySelectorAll('.slot img').length, window.did.bad ?? null]"), [0, null]);
});

test("offsets are there only when asked for, and a screen reader gets the same as the eye", async (t) => {
  const { page } = await shown(holding([ONE, null]));
  assert.equal(await page.run("document.querySelector('#step details').open"), false);
  const eye = await page.run("document.getElementById('step').innerText");
  assert.doesNotMatch(eye, /0x/);
  assert.match(eye, /didn't read your settings/);
  await page.run("document.querySelector('#step summary').click()");
  const rows = await page.run("[...document.querySelectorAll('#step tbody tr')].map((row) => [...row.children].map((cell) => cell.textContent))");
  assert.deepEqual(rows[0], ["The settings of your firmware, with your Wi-Fi networks and their passwords", "20 KB", "0x9000", "nvs"]);
  assert.equal(rows.length, 6);
  if (!page.heard) return t.skip("this browser does not give what a screen reader gets");
  const heard = await page.heard(), said = heard.filter(([role]) => role === "StaticText").map(([, text]) => text);
  let from = 0;
  for (const text of ["First slot", "one", "1.0", "Your reader starts this one.", "Second slot", "Empty"]) assert.ok((from = said.indexOf(text, from)) >= 0, text);
  assert.ok(heard.some(([role, name]) => role === "list" && name === "The slots for a firmware"));
  assert.equal(heard.filter(([role]) => role === "columnheader").length, 4);
});

test("a long read can be stopped, and the reader is told to restart", async () => {
  const chip = made({ flash: holding([described("long", "1", 0x700000), null]) });
  const page = await pages.opened(chip);
  await page.connect();
  assert.ok(await page.until("document.querySelector('#step progress')?.value > 0 && !document.querySelector('#step progress').closest('[hidden]')", 20000));
  assert.match(await page.run("document.querySelector('#step [role=status]').textContent"), /Reading the firmware in the first slot/);
  await page.press("(b) => b.textContent === 'Stop'");
  assert.ok(await page.until("document.querySelector('#step h1').textContent === 'You stopped it'", 20000));
  assert.match(await page.run("document.getElementById('step').textContent"), /Nothing was written.*told it to restart/);
  assert.ok(chip.commands.filter(({ op }) => op === 0xd2).reduce((sum, { data }) => sum + data.readUInt32LE(4), 0) < 0x700000);
  assert.deepEqual(await page.run("window.did.asked"), []);
  harmless(chip);
});
