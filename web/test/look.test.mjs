// What the built page shows of a reader's two slots, for the states that lead nowhere else, and how it reads them.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { described, holding, image } from "./made.mjs";
import { box, harmless, made, opener, restarted, text } from "./opened.mjs";

const pages = opener();
before(pages.begin);
after(pages.end);

const ONE = described("one", "1.0"), TWO = described("two", "2.0", 0xb000);

async function shown(flash, more = {}) {
  const chip = made({ flash, ...more }), page = await pages.opened(chip, { releases: { "": [] } });
  await page.end();
  harmless(chip);
  return { chip, page };
}

test("an update on trial that can't start holds nothing up where nothing else starts", async () => {
  const { page } = await shown(holding([null, Buffer.from(TWO).fill(0xff, 0x5000)], [[1, 2], [2, 1]]));
  assert.match(await page.run(text), /^This is on your reader.*Give it a firmware\./);
});

test("an update on trial has to start first, and one that was undone may not start", async () => {
  const [trial, undone] = await Promise.all([1, 4].map((state) => shown(holding([ONE, TWO], [[1, 2], [2, state]]))));
  assert.match(await trial.page.run(text), /^An update isn't finishedUnplug your reader and let it start once\. Then connect it again\.Back$/);
  assert.ok(restarted(trial.chip));
  assert.deepEqual([await box(undone.page, 0), await box(undone.page, 1)], [["one", "1.0"], ["two", "It may not start", "Replace"]]);
});

test("a slot that the reader does not give leads nowhere", async () => {
  // The check reads its header, and the last question for the slot is for all of it.
  const { page } = await shown(holding([ONE, TWO]), { refuses: (op, data) => op === 0xd2 && data.readUInt32LE(0) >= 0x7f0000 && data.readUInt32LE(4) > 0x4000 });
  assert.match(await page.run(text), /^The page can't read your readerNothing was written to it\./);
});

test("a name from the reader is text, and one that cannot be shown is none", async () => {
  const markup = "<img src=x onerror=did.bad=1>", { page } = await shown(holding([described(markup, "1"), described("Nothing\nwas written", "\x1b[2J")]));
  assert.equal((await box(page, 0))[0], markup);
  assert.equal((await box(page, 1))[0], "My firmware");
  assert.deepEqual(await page.run("[document.querySelectorAll('#step img, #reader img').length, window.did.bad ?? null]"), [0, null]);
  const nameless = await shown(holding([image("x"), null]));
  assert.equal((await box(nameless.page, 0))[0], "My firmware");
});

test("a screen reader gets the boxes in the order of the eye", async (t) => {
  const { page } = await shown(holding([ONE, null]));
  if (!page.heard) return t.skip("this browser does not give what a screen reader gets");
  const heard = await page.heard(), said = heard.filter(([role]) => role === "StaticText").map(([, words]) => words);
  let from = 0;
  for (const words of ["one", "1.0", "Empty", "Room for a second firmware", "Add a firmware"]) assert.ok((from = said.indexOf(words, from)) >= 0, words);
  assert.ok(heard.some(([role, name]) => role === "list" && name === "The slots for a firmware"));
  assert.ok(heard.some(([role, name]) => role === "textbox" && name === "Name 1 in the menu"));
});

test("while the reader is read its screen stays, and the logo leads nowhere", async () => {
  const chip = made({ flash: holding([described("long", "1", 0x700000), null]) }), page = await pages.opened(chip, { releases: { "": [] } });
  await page.connect();
  assert.ok(await page.until("document.querySelector('#step progress')?.value > 0", 20000));
  assert.match(await page.run(text), /^Looking at your readerIts screen won't change\.$/);
  assert.equal(await page.run("(document.getElementById('home').click(), document.getElementById('home').ariaDisabled)"), "true");
  assert.match(await page.run(text), /^Looking at your reader/);
  assert.ok(await page.until("document.querySelectorAll('.slot').length === 2", 30000));
  harmless(chip);
});
