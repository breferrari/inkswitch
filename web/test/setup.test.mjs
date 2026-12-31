// The set-up from the built page that can write: the list, the typed yes, the writes, and how each end leaves the reader. The reader is a
// made chip. That the page and the command line write the same is in installer/cli/tests/page_setup.rs.
// Build it first: `node web/build.mjs --untried --to web/build-untried`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, describe, test } from "node:test";
import { described, holding } from "./made.mjs";
import { FOLDER, UNTRIED, buttons, give, harmless, opener, owned, restarted, text, toChoice } from "./opened.mjs";

const pages = opener(UNTRIED), normal = opener();
before(() => Promise.all([pages.begin(), normal.begin()]));
after(() => Promise.all([pages.end(), normal.end()]));

const ONE = described("one", "1.0"), TWO = described("two", "2.0", 0xb000), NEW = described("three", "3.0", 0x21000), OTHER = described("four", "4.0");
const BEGIN = 0x02, DATA = 0x03;
const alone = () => owned(holding([ONE, null], [[1, 2]])), both = () => owned(holding([ONE, TWO], [[1, 2]], "whole"));
/** As its maker's own update leaves it: two whole firmwares, and no inkswitch. */
const updated = () => owned(holding([ONE, TWO], [[1, 2]])), LONG = described("long", "3.0", 0x60000);
const click = (page, words) => page.press(`(b) => b.textContent.startsWith(${JSON.stringify(words)})`);
const has = async (page, words, ms = 90000) => assert.ok(await page.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await page.run(text));
const says = async (page, words) => assert.ok(await page.until(`${words}.test(${text})`, 60000), `${words}: ${await page.run(text)}`);
const fill = (page, id, words) => page.run(`(document.getElementById('${id}').value = ${JSON.stringify(words)}, 0)`);
const writes = (chip) => chip.commands.filter(({ op }) => op === BEGIN || op === DATA).length;

/** To the names, with these files of the owner's own. `goes` is the button of the firmware that goes, if one has to. */
async function atNames(chip, files, goes) {
  const page = await pages.opened(chip, { releases: { "": [] }, more: FOLDER });
  await page.end();
  await toChoice(page);
  assert.ok(!restarted(chip), "the reader stays connected after its backup");
  await page.press(`(b) => b.className === 'many' && b.children[0].textContent === '${files.length}'`);
  if (goes) await click(page, goes);
  for (const name of ["A file of your own", "Another file of your own"].slice(0, files.length)) await click(page, name);
  await click(page, "Go on");
  for (const [i, bytes] of files.entries()) {
    await give(page, [[`${i}.bin`, bytes]]);
    await says(page, new RegExp(`${i}\\.bin`));
    if (await page.run(`${buttons}.some((b) => b.textContent === 'A file of your own' && b.closest('.note'))`)) await page.press("(b) => b.closest('.note') && !b.disabled");
  }
  await click(page, "Go on");
  await has(page, "The files fit your reader");
  return page;
}
async function atList(...how) {
  const page = await atNames(...how);
  await click(page, "Show me the list");
  await has(page, "This is what your reader gets");
  return page;
}
async function yes(page, words = "yes") {
  await fill(page, "yes", words);
  await click(page, "Set up my reader");
}

// Each has a page and a chip of its own. More than two at once are slow for each other on a small computer.
describe("the set-up", { concurrency: 2 }, () => {
  test("a reader with one firmware gets inkswitch and a second one, after the typed yes", async () => {
    const chip = alone(), was = Buffer.from(chip.flash), page = await atList(chip, [NEW]);
    const list = await page.run(text);
    assert.match(list, /Now.*First slotone1\.0.*Second slotEmpty.*Afterwards.*First slotone1\.0.*begins on this one.*Second slotthree3\.0/);
    assert.match(list, /Nothing is written before you say yes.*What changes.*oneFirst slot\. It stays\..*threeSecond slot\. It is new\./);
    assert.match(list, /can't tell whether it was tried/);
    assert.match(list, /inkswitch comes with it.*The menu begins on one.*loader and the partition table are replaced.*marked as read-only/);
    assert.match(list, /Nobody looked at what these two versions do to each other/);
    assert.match(list, /-\d{4}-\d\d-\d\d\.bin.*\.bin\.toml/, "the files of the backup");
    assert.match(list, /In steps? 1.*one starts from the first slot: the one that starts now.*nothing starts until the backup is back over USB/);
    harmless(chip, { backup: true });
    await yes(page, "YES");
    await has(page, "Your reader is set up");
    assert.ok(restarted(chip));
    assert.ok(chip.flash.subarray(0x10000, 0x10000 + ONE.length).equals(ONE) && chip.flash.subarray(0x7b0000, 0x7b0000 + NEW.length).equals(NEW));
    for (const [file, at] of [["bootloader/build/bootloader/bootloader.bin", 0], ["menu/build/inkswitch_menu.bin", 0xf50000]]) {
      const image = readFileSync(new URL(`../../${file}`, import.meta.url));
      assert.ok(chip.flash.subarray(at, at + image.length).equals(image), file);
    }
    for (const [from, to] of [[0x9000, 0xe000], [0xfd0000, 0x1000000]]) assert.ok(chip.flash.subarray(from, to).equals(was.subarray(from, to)), "the owner's settings");
  });

  test("without a yes nothing is written, and the owner can go back and on", async () => {
    const chip = both(), page = await atList(chip, [NEW], "two");
    assert.match(await page.run(text), /two goes\. Afterwards it is only in your backup.*The loader stays|two goes.*loader and the partition table stay/);
    await yes(page, "maybe");
    await says(page, /You didn't type yes, so nothing was written/);
    await click(page, "Back");
    await has(page, "Get the file");
    await click(page, "Go on");
    await has(page, "The files fit your reader");
    harmless(chip, { backup: true });
    await click(page, "Not now");
    await has(page, "You stopped it");
    assert.ok(restarted(chip) && writes(chip) === 0);
  });

  test("two versions of one firmware get two names, and the same name twice is said at the field", async () => {
    const page = await atNames(both(), [described("three", "3.0"), described("three", "3.1")]);
    assert.deepEqual(await page.run("[0, 1].map((i) => document.getElementById(`name-${i}`).value)"), ["three 3.0", "three 3.1"]);
    await fill(page, "name-1", "three 3.0");
    await click(page, "Show me the list");
    await says(page, /same name/i);
    await fill(page, "name-1", "");
    await click(page, "Show me the list");
    await says(page, /role|name/);
    await has(page, "The files fit your reader");
    await fill(page, "name-1", "Mine");
    await click(page, "Show me the list");
    await has(page, "This is what your reader gets");
    assert.match(await page.run(text), /Mine.*versions of the same firmware, so the slots are not marked|Mine.*marked as read-only/);
  });

  for (const [where, reader, file, goes, at, then] of [
    ["in the free slot", alone, NEW, null, 0x7c0000, /This fits the.*First slotone.*Your reader starts this one.*Was a set-up cut off on this reader\?.*Restore that first/], // no slot begins there yet, so nothing has changed for the owner
    ["in a slot that is replaced", updated, LONG, "two", 0x7f4000, /First slotone.*Second slotEmpty.*Was a set-up cut off on this reader\?.*Restore that first/], // over the beginning of the second one
    ["where both are taken", both, NEW, "two", 0x7c0000, /A set-up that was cut off looks like this.*your earlier backup still has what was here\. Restore that first/],
    ["in the loader", alone, NEW, null, 0x4000, /A part of inkswitch is on it\. An install that was cut off looks like this.*Restore a backup/], // the loader
  ])
    test(`a cut ${where} leaves the reader alone, and the page opened anew leads to the backup`, async () => {
      const chip = reader(), was = Buffer.from(chip.flash), page = await atList(chip, [file], goes);
      chip.silent = (op) => (chip.gone ||= op === DATA && chip.writing === at);
      await yes(page);
      await has(page, "The set-up was cut off");
      const said = await page.run(text);
      assert.match(said, /Your backup brings your reader back.*restore a backup, and give these two files.*\.bin.*\.toml/);
      assert.ok(!restarted(chip));
      assert.ok(!chip.flash.equals(was));
      // The page opened anew sees a damaged slot, and leads to the restore.
      Object.assign(chip, { gone: false, silent: () => false });
      const again = await pages.opened(chip, { releases: { "": [] } });
      assert.match(await again.end(), then);
    });

  test("a reader that changed after its backup is left as it is", async () => {
    const chip = alone(), page = await atList(chip, [NEW]);
    chip.flash.write("changed", 0x10100, "latin1");
    await yes(page);
    await has(page, "Nothing was set up");
    assert.match(await page.run(text), /Nothing was written to your reader/);
    assert.ok(writes(chip) === 0 && restarted(chip));
  });

  test("a write that arrives wrong is written again, and after three times it ends", async () => {
    await Promise.all([[1, "Your reader is set up"], [Infinity, "The set-up was cut off"]].map(async ([times, end]) => {
      const chip = alone(), page = await atList(chip, [NEW]), receive = chip.receive.bind(chip);
      let wrong = 0;
      chip.receive = (bytes) => {
        receive(bytes);
        const last = chip.commands.at(-1);
        if (last?.op === DATA && chip.writing > 0x7b0000 && chip.writing <= 0x7c0000 && wrong < times && last !== chip.hurt) (chip.hurt = last), wrong++, (chip.flash[chip.writing - 1] ^= 1);
      };
      await yes(page);
      await has(page, end);
      assert.ok(wrong >= 1);
    }));
  });

  test("the page that cannot write restarts the reader after its backup, and offers no set-up", async () => {
    const chip = alone(), page = await normal.opened(chip, { releases: { "": [] }, more: FOLDER });
    await page.end();
    await click(page, "Save a backup");
    await click(page, "Choose a folder");
    await has(page, "Your backup is saved");
    assert.ok(restarted(chip));
    assert.doesNotMatch(await page.run(text), /still connected/);
  });
});
