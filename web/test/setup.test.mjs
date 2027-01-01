// The set-up from the built page that can write: the one click, the writes, and how each end leaves the reader. The reader is a
// made chip. That the page and the command line write the same is in installer/cli/tests/page_setup.rs.
// Build it first: `node web/build.mjs --untried --to web/build-untried`.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { after, before, describe, test } from "node:test";
import { described, holding } from "./made.mjs";
import { TAKEN, UNTRIED, giveOwn, harmless, opener, owned, rename, restarted, text, toBackup, toRestore } from "./opened.mjs";

const pages = opener(UNTRIED), normal = opener();
before(() => Promise.all([pages.begin(), normal.begin()]));
after(() => Promise.all([pages.end(), normal.end()]));

const ONE = described("one", "1.0"), TWO = described("two", "2.0", 0xb000), NEW = described("three", "3.0", 0x21000), OTHER = described("four", "4.0");
const BEGIN = 0x02, DATA = 0x03, READ = 0xd2, MD5 = 0x13;
const alone = () => owned(holding([ONE, null], [[1, 2]])), both = () => owned(holding([ONE, TWO], [[1, 2]], "whole"));
/** As its maker's own update leaves it: two whole firmwares, and no inkswitch. */
const updated = () => owned(holding([ONE, described("two", "2.0", 0x90000)], [[1, 2]])), LONG = described("long", "3.0", 0x60000);
/** Nothing on it starts. */
const dead = () => owned(holding([Buffer.from(ONE).fill(0xff, 0x5000), null], [[1, 2]]));
const click = (page, words) => page.press(`(b) => b.textContent.startsWith(${JSON.stringify(words)})`);
const has = async (page, words, ms = 90000) => assert.ok(await page.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await page.run(text));
const writes = (chip) => chip.commands.filter(({ op }) => op === BEGIN || op === DATA).length;

/** To the choice, with these files of the owner's own, and the words on the button. `at` has the box of each. */
async function ready(chip, files, at = files.map((_, i) => (files.length > 1 ? i : 1)), names = []) {
  const page = await pages.opened(chip, { releases: { "": [] }, more: TAKEN });
  await page.end();
  for (const [i, bytes] of files.entries()) await giveOwn(page, at[i], bytes);
  for (const [row, name] of names.entries()) if (name) await rename(page, row, name);
  return page;
}
const begin = (page) => page.press("(b) => b.className === 'go'");
const whole = (page) => page.run("document.querySelector('#step .all').textContent");
const menu = (page) => page.run("[...document.querySelectorAll('.reader .row')].map((row) => row.textContent)");

// Each has a page and a chip of its own. More than two at once are slow for each other on a small computer.
/** The name and the flags of each part in the table of a chip. */
const chipTable = ({ flash }) => Array.from({ length: 95 }, (_, i) => flash.subarray(0x8000 + i * 32, 0x8020 + i * 32)).filter((entry) => entry.readUInt16LE(0) === 0x50aa).map((entry) => [entry.toString("latin1", 12, 28).replace(/\0.*/, ""), entry.readUInt32LE(28)]);

describe("the set-up", { concurrency: 2 }, () => {
  test("one click saves the backup, writes and checks, and nothing else is asked", async () => {
    const chip = alone(), was = Buffer.from(chip.flash), page = await ready(chip, [NEW]);
    assert.match(await page.run(text), /Your books stay\.Keep the cable in until it's done.*Add my firmware.*Everything that changes/);
    assert.ok(await page.run("!document.querySelector('#step details').open"));
    assert.match(await whole(page), /^On your reader nowFirst slot: one 1\.0Second slot: emptyYour settings.*What is writtenThe boot menuSecond slot: My firmwareThe names in the menuBoth slots are marked as read-only, [^]*come back to this page\.What staysYour books and everything else on the cardYour settings, with your Wi-Fi networks and passwordsFirst slot: one 1\.0$/);
    harmless(chip);
    await page.run(`(window.seen = new Set(), new MutationObserver(() => window.seen.add([document.querySelector("#step h1")?.textContent, ...[...document.querySelectorAll(".going li")].map((li) => li.textContent + ":" + li.className)].join(" "))).observe(document.getElementById("step"), { subtree: true, childList: true, attributes: true }), 0)`);
    await begin(page);
    await has(page, "Your reader is set up");
    const seen = await page.run("[...window.seen]");
    for (const one of ["Saving a backup Save a backup:now Write to your reader: Check it:", "Writing to your reader Save a backup:turning Write to your reader:now Check it:"]) assert.ok(seen.includes(one), `${one} in ${seen.join("\n")}`);
    // A made chip can be done with the writes before the first box has turned.
    assert.ok(seen.some((one) => /^(Writing|Checking) .*Save a backup:done/.test(one)), seen.join("\n"));
    assert.ok(seen.some((one) => one.startsWith("Checking ") && one.endsWith("Check it:now")));
    assert.match(await page.run(text), /^Your reader is set upUnplug it and press Power\. The menu opens\.Your backup is \S+\.zip in your downloads.*Nothing happens\? Press Reset, then Power\.To change or undo this, come back to this page\.$/);
    assert.equal((await page.run("Object.keys(window.taken)")).length, 1, "one download");
    assert.deepEqual(await menu(page), ["one1.0last used", "My firmware3.0"]);
    assert.deepEqual(await page.run("[...document.querySelectorAll('.reader .on')].map((key) => key.textContent).sort()"), ["Power", "Reset"]);
    assert.ok(restarted(chip));
    assert.ok(chip.flash.subarray(0x10000, 0x10000 + ONE.length).equals(ONE) && chip.flash.subarray(0x7b0000, 0x7b0000 + NEW.length).equals(NEW));
    for (const [file, at] of [["bootloader/build/bootloader/bootloader.bin", 0], ["menu/build/inkswitch_menu.bin", 0xf50000]]) {
      const image = readFileSync(new URL(`../../${file}`, import.meta.url));
      assert.ok(chip.flash.subarray(at, at + image.length).equals(image), file);
    }
    for (const [from, to] of [[0x9000, 0xe000], [0xfd0000, 0x1000000]]) assert.ok(chip.flash.subarray(from, to).equals(was.subarray(from, to)), "the owner's settings");
  });

  test("what changes stays unfolded while the owner changes the choice, and names what goes", async () => {
    const page = await ready(both(), [NEW]);
    await page.run("(document.querySelector('#step details').open = true, 0)");
    assert.match(await whole(page), /Second slot: two 2\.0.*What is writtenSecond slot: My firmware.*What staysYour books.*First slot: one 1\.0$/);
    await giveOwn(page, 0, OTHER);
    assert.ok(await page.run("document.querySelector('#step details').open"));
    assert.match(await page.run(text), /one and two are removed\. They stay in your backup/);
    assert.match(await whole(page), /What is writtenFirst slot: My firmware.*Second slot: My firmware.*What staysYour books and everything else on the cardYour settings, with your Wi-Fi networks and passwords$/);
  });

  test("the list says of the boot menu, the read-only mark and a firmware's own update only what is so", async () => {
    const marked = /Both slots are marked as read-only/, old = described("three", "3.0", 0x9000, "", "v4.4.7");
    const one = owned(holding([described("one", "1.0"), described("one", "1.1", 0xa000)])), renamed = await ready(one, [], [], ["Daily"]);
    assert.doesNotMatch(await whole(renamed), marked, "one firmware in two versions");
    await giveOwn(renamed, 0, described("one", "1.0"));
    assert.doesNotMatch(await whole(renamed), marked, "the very file that the slot holds");
    await giveOwn(renamed, 0, described("one", "1.2"));
    assert.match(await whole(renamed), marked, "a third version");
    await giveOwn(renamed, 0, described("one", "1.0"));
    await begin(renamed);
    await has(renamed, "Your reader is set up");
    const flags = [0, 1].map((i) => chipTable(one).find(([name]) => name === `app${i}`)[1]);
    assert.deepEqual(flags, [0, 0]);

    const two = await ready(both(), [], [], ["Daily"]);
    assert.match(await whole(two), marked, "two firmwares, and only a name changes");
    assert.doesNotMatch(await whole(two), /Don't use the update/);
    const ignores = await ready(both(), [old], [1], [null, "Old one"]);
    assert.match(await whole(ignores), /come back to this page\.Don't use the update of Old one itself\. It may replace the other one\.What stays/);
    const box = (page, i) => page.run(`document.querySelectorAll('.slot')[${i}].textContent`);
    assert.match(await box(ignores, 1), /Don't use the update of Old one itself\. It may replace the other one\.replaces two/);
    assert.doesNotMatch(await box(ignores, 0) + (await box(two, 0)), /Don't use/);
    const stays = await ready(owned(holding([ONE, old])), [], [], ["Daily"]);
    assert.match(await box(stays, 1), /Don't use the update of .+ itself\. It may replace the other one\.Replace$/, "one that stays");
    const ours = await ready(owned(holding([ONE, TWO], [[1, 2]], "whole")), [NEW]);
    assert.doesNotMatch(await whole(ours), /The boot menu/);
  });

  test("the menu gets the names that the owner typed, and two of the owner's own are told apart", async () => {
    await Promise.all([[[described("three", "3.0"), described("three", "3.1")], [null, "Mine"], ["My firmware3.0last used", "Mine3.1"]], [[NEW, OTHER], [], ["My firmware (first)3.0last used", "My firmware (second)4.0"]]].map(async ([files, names, then]) => {
      const page = await ready(both(), files, [0, 1], names);
      await begin(page);
      await has(page, "Your reader is set up");
      assert.deepEqual(await menu(page), then);
    }));
  });

  test("a reader on which nothing starts gets a new firmware", async () => {
    const chip = dead(), page = await ready(chip, [NEW], [0]);
    assert.doesNotMatch(await whole(page), /read-only/);
    await begin(page);
    await has(page, "Your reader is set up");
    assert.ok(restarted(chip) && chip.flash.subarray(0x10000, 0x10000 + NEW.length).equals(NEW));
  });

  test("another name alone is written too", async () => {
    const chip = both(), page = await ready(chip, [], [], ["Daily"]);
    await begin(page);
    await has(page, "Your reader is set up");
    assert.ok(chip.flash.subarray(0x10000, 0x10000 + ONE.length).equals(ONE) && chip.flash.includes("Daily"));
  });

  test("a cable that comes out before the first write leads back to the same work, without another choice", async () => {
    const chip = alone(), page = await ready(chip, [NEW]);
    chip.silent = (op) => (chip.gone ||= op === READ);
    await begin(page);
    await has(page, "The connection ended");
    assert.equal(await page.run(text), "The connection endedNothing was written to your reader.Plug the cable in again.Try again");
    assert.equal(writes(chip), 0);
    Object.assign(chip, { gone: false, silent: () => false });
    await click(page, "Try again");
    await has(page, "Your reader is set up");
    assert.ok(chip.flash.subarray(0x7b0000, 0x7b0000 + NEW.length).equals(NEW));
  });

  test("a reader that is still not there after the cable came out leads to the list of the browser, and not round", async () => {
    const chip = alone(), page = await ready(chip, [NEW]);
    await page.run("(window.said = [], console.error = (error) => window.said.push(error.message), 0)");
    chip.silent = (op) => (chip.gone ||= op === READ);
    await begin(page);
    await has(page, "The connection ended");
    assert.equal(await page.run("window.said.length"), 1, "the console has the cause");
    chip.silent = () => true; // the port opens, and nobody answers
    chip.gone = false;
    const asked = await page.run("window.did.picked");
    await click(page, "Try again");
    await has(page, "The page can't read your reader");
    assert.equal(await page.run("window.did.picked"), asked, "the browser knows this port");
    await click(page, "Try again");
    await click(page, "Connect");
    await page.until(`window.did.picked > ${asked}`, 5000);
    assert.equal(await page.run("window.did.picked"), asked + 1);
    assert.equal(writes(chip), 0);
  });
  test("another reader after the cable came out is shown, and not written", async () => {
    const chip = alone(), page = await ready(chip, [NEW]);
    chip.silent = (op) => (chip.gone ||= op === READ);
    await begin(page);
    await has(page, "The connection ended");
    Object.assign(chip, { gone: false, silent: () => false, flash: both().flash });
    await click(page, "Try again");
    await has(page, "This is on your reader");
    assert.equal(writes(chip), 0);
  });

  for (const [where, reader, file, at, then] of [
    ["in the free slot", alone, NEW, 0x7c0000, /This is on your readerAdd a second firmware\.one1\.0EmptyRoom for a second firmware/], // no slot begins there yet, so nothing has changed for the owner
    ["in a slot that is replaced", updated, LONG, 0x7f4000, /EmptyWas a set-up cut off\? Then restore your backup first\..*Restore a backup$/], // over the beginning of the second one
    ["where both are taken", both, NEW, 0x7c0000, /Damaged firmwareIt may not start.*Restore a backup$/],
    ["in the loader", alone, NEW, 0x4000, /^The set-up was cut off.*Restore the backup from before it\.Restore a backupBack$/],
    ["in the loader, where nothing started before,", dead, NEW, 0x4000, /^The set-up was cut off.*Restore the backup from before it\.Restore a backupBack$/],
  ])
    test(`a cut ${where} is put back with one click, and the page opened anew leads to the backup`, async () => {
      const chip = reader(), was = Buffer.from(chip.flash), page = await ready(chip, [file]);
      chip.silent = (op) => (chip.gone ||= op === DATA && chip.writing === at);
      await begin(page);
      await has(page, "The set-up was cut off");
      assert.equal(await page.run(text), "The set-up was cut offYour reader may not start now, and that can be fixed.Check the cable and continue, on this computer.ContinuePut it back as it was");
      assert.ok(!restarted(chip));
      assert.ok(!chip.flash.equals(was));
      const left = Buffer.from(chip.flash), alive = { gone: false, silent: () => false };
      Object.assign(chip, alive);
      await page.run(`import(new URL("../files/kept.js", document.querySelector("script[type=module][src]").src)).then(async ({ kept, forget }) => { for (const { id } of await kept()) await forget(id); })`); // as under "About this version"
      await click(page, "Put it back as it was");
      await has(page, "Your backup is back");
      assert.ok(chip.flash.equals(was));
      // The same cut for the page opened anew, which knows nothing of it.
      Object.assign(chip, alive, { flash: left });
      const again = await pages.opened(chip, { releases: { "": [] } });
      assert.match(await again.end(), then);
    });

  const CUT = "The set-up was cut off", alive = { gone: false, silent: () => false };
  /** Begins, and takes the cable out once the chip wrote up to this address. */
  const cutAt = async (chip, page, at, go = () => begin(page)) => {
    chip.silent = (op) => (chip.gone ||= op === DATA && chip.writing === at);
    await go();
    await page.until(`document.querySelector('#step h1')?.textContent !== ${JSON.stringify(CUT)}`, 5000);
    await has(page, CUT);
    Object.assign(chip, alive);
  };
  /** The page opened anew in the same browser, with the reader connected. */
  const anew = async (page) => {
    const other = await page.window();
    await other.end();
    return other;
  };

  for (const [where, reader, file, at] of [
    ["in the free slot", alone, NEW, 0x7c0000],
    ["in a slot that is replaced", updated, LONG, 0x7f4000],
    ["in the menu app", alone, NEW, 0xf60000],
    ["in the table", alone, NEW, 0x8000],
    ["in the loader", alone, NEW, 0x4000],
    ["in the loader, where nothing started before,", dead, NEW, 0x4000],
  ])
    test(`a cut ${where} is finished with one click, by the same page and by one opened anew`, async () => {
      const whole = reader(), uncut = await ready(whole, [file]);
      await begin(uncut);
      await has(uncut, "Your reader is set up");
      const chip = reader(), page = await ready(chip, [file]);
      await cutAt(chip, page, at);
      assert.ok(!restarted(chip));
      const left = Buffer.from(chip.flash), other = await anew(page);
      const said = "The set-up was cut offYour reader may not start now, and that can be fixed.Check the cable and continue, on this computer.ContinuePut it back as it was";
      assert.deepEqual([await page.run(text), await other.run(text)], [said, said]);
      const before = writes(chip);
      await click(other, "Continue");
      await has(other, "Your reader is set up");
      assert.ok(chip.flash.equals(whole.flash), "it ends as if nothing was cut");
      assert.ok(restarted(chip) && writes(chip) - before <= writes(whole) - (at < 0x10000 ? 10 : 0), "what was there is not written again");
      assert.match(await other.run(text), /^Your reader is set upUnplug it.*Your backup is \S+\.zip in your downloads/);
      assert.deepEqual(await menu(other), await menu(uncut));
      assert.match(await (await page.window()).end(), /^This is on your reader/, "once it is done, nothing is begun");
      // The page that began still has all of it.
      Object.assign(chip, { flash: left });
      await click(page, "Continue");
      await has(page, "Your reader is set up");
      assert.ok(chip.flash.equals(whole.flash));
    });

  test("a set-up that goes on can be cut again, and put back from a page opened anew", async () => {
    const chip = alone(), was = Buffer.from(chip.flash), page = await ready(chip, [NEW]);
    await cutAt(chip, page, 0x7c0000);
    await cutAt(chip, page, 0x4000, () => click(page, "Continue"));
    const other = await anew(page);
    await click(other, "Put it back as it was");
    await has(other, "Your backup is back");
    assert.ok(chip.flash.equals(was));
    assert.match(await (await page.window()).end(), /^This is on your reader/, "what was undone is not begun any more");
  });

  test("the list of what was done is there while it goes on", async () => {
    const chip = alone(), page = await ready(chip, [NEW]);
    await cutAt(chip, page, 0x7c0000);
    await page.run(`(window.seen = new Set(), new MutationObserver(() => window.seen.add([document.querySelector("#step h1")?.textContent, ...[...document.querySelectorAll(".going li")].map((li) => li.textContent + ":" + li.className)].join(" "))).observe(document.getElementById("step"), { subtree: true, childList: true, attributes: true }), 0)`);
    await click(page, "Continue");
    await has(page, "Your reader is set up");
    const seen = await page.run("[...window.seen]");
    assert.ok(seen.includes("Writing to your reader Save a backup:done Write to your reader:now Check it:"), seen.join("\n"));
    assert.ok(!seen.some((one) => one.startsWith("Saving")), "no second backup");
  });

  test("a reader that was used since is not written, and the way back is still there", async () => {
    for (const [at, then] of [[0x7c0000, /^This is on your reader.*Restore a backup$/], [0x4000, /^The set-up was cut off.*Restore the backup from before it\.Restore a backupBack$/]]) {
      const chip = alone(), page = await ready(chip, [NEW]);
      await cutAt(chip, page, at);
      chip.flash[0x10100] ^= 1; // the firmware that was there is another one now
      if (at === 0x7c0000) TWO.copy(chip.flash, 0x10000);
      const before = writes(chip);
      await click(page, "Continue");
      await has(page, "Your reader has changed");
      await click(page, "Look again");
      await page.until(`!/^(Your reader has changed|Looking)/.test(${text})`, 30000);
      const other = await anew(page);
      for (const one of [page, other]) assert.match(await one.run(text), then);
      assert.equal(writes(chip), before);
      await toRestore(other);
      await other.until("document.querySelector('#step .kept')", 10000);
      assert.ok(await other.run("document.querySelectorAll('#step .kept li').length === 1"), await other.run(text));
    }
  });

  test("a list of which nothing or all is on the reader is no cut: the page shows what is there, and writes nothing", async () => {
    for (const how of ["closed before the first write", "put back by another hand", "closed after the last write"]) {
      const chip = alone(), was = Buffer.from(chip.flash), page = await ready(chip, [NEW]), whole = alone();
      if (how === "closed after the last write") {
        const uncut = await ready(whole, [NEW]);
        await begin(uncut);
        await has(uncut, "Your reader is set up");
      }
      await cutAt(chip, page, 0x7c0000);
      if (how !== "closed after the last write") chip.flash = Buffer.from(was);
      else chip.flash = Buffer.from(whole.flash);
      const before = writes(chip), other = await anew(page), lists = `import(new URL("../files/begun.js", document.querySelector("script[type=module][src]").src)).then(async ({ begun }) => (await begun()).length)`;
      assert.match(await other.run(text), /^This is on your reader/, how);
      assert.deepEqual([await other.run(lists), writes(chip)], [0, before], how);
      // The page that was open all the time, with its list, does no more than that either.
      await click(page, "Continue");
      await has(page, how === "closed after the last write" ? "Your reader is set up" : "Your reader has changed");
      assert.equal(writes(chip), before, how);
    }
  });

  test("each of two readers that were cut goes on with its own list, and a third one has none", async () => {
    const one = alone(), page = await ready(one, [NEW]), first = Buffer.from(one.flash);
    await cutAt(one, page, 0x7c0000);
    const left = Buffer.from(one.flash);
    Object.assign(one, { flash: both().flash }), one.registers.set(0x60007044, 0xac);
    const second = await page.window();
    assert.match(await second.end(), /^This is on your reader/, "another reader");
    await giveOwn(second, 1, NEW);
    await cutAt(one, second, 0x7c0000);
    one.registers.set(0x60007044, 0xad);
    assert.doesNotMatch(await (await page.window()).end(), /Continue/, "a third one");
    Object.assign(one, { flash: left }), one.registers.set(0x60007044, 0xab);
    const again = await anew(page);
    await click(again, "Put it back as it was");
    await has(again, "Your backup is back");
    assert.ok(one.flash.equals(first));
  });

  test("without its backup, or without room for the list, a page opened anew leads to the restore", async () => {
    const chip = alone(), page = await ready(chip, [NEW]);
    await cutAt(chip, page, 0x4000);
    await page.run(`import(new URL("../files/kept.js", document.querySelector("script[type=module][src]").src)).then(async ({ kept, forget }) => { for (const { id } of await kept()) await forget(id); })`);
    const count = (one) => one.run(`import(new URL("../files/begun.js", document.querySelector("script[type=module][src]").src)).then(async ({ begun }) => (await begun()).length)`);
    assert.equal(await count(page), 0, "the list goes with it");
    assert.match(await (await anew(page)).run(text), /^The set-up was cut off.*Restore the backup from before it\.Restore a backupBack$/);

    const full = alone(), small = await ready(full, [NEW]);
    await small.run(`(() => { const get = FileSystemDirectoryHandle.prototype.getFileHandle; FileSystemDirectoryHandle.prototype.getFileHandle = function (name, ...more) { if (name === "list.bin") throw new DOMException("made up", "QuotaExceededError"); return get.call(this, name, ...more); }; return 0; })()`);
    await cutAt(full, small, 0x4000);
    assert.match(await (await anew(small)).run(text), /Restore the backup from before it/);
    await click(small, "Continue");
    await has(small, "Your reader is set up");
  });

  test("a damaged table without parts of inkswitch is no set-up that was cut off, and leads to the restore", async () => {
    const chip = alone();
    chip.flash.fill(0, 0x8000, 0x9000);
    const page = await pages.opened(chip, { releases: { "": [] } });
    assert.match(await page.end(), /^Your reader needs a repair.*Restore a backup of it\.Restore a backupBack$/);
    assert.ok(!restarted(chip));
  });

  test("a reader that is not as the page showed it, or changes after its backup, is left as it is", async () => {
    await Promise.all([READ, MD5].map(async (when) => {
      const chip = alone(), page = await ready(chip, [NEW]);
      let count = 0;
      // Before the read of the backup the firmware is another one. After its checksum one byte of it is.
      chip.silent = (op) => { if (op === when && !count++) when === READ ? TWO.copy(chip.flash, 0x10000) : setTimeout(() => (chip.flash[0x10100] ^= 1)); return false; };
      await begin(page);
      await has(page, "Your reader has changed");
      assert.equal(await page.run(text), "Your reader has changedNothing was written to it.It is not as the page saw it before.Look again");
      assert.equal(writes(chip), 0);
      chip.silent = () => false;
      await click(page, "Look again");
      await page.until(`/^This is on your reader/.test(${text})`, 30000);
      assert.match(await page.run(text), when === READ ? /two2\.0/ : /Damaged firmware/);
    }));
  });

  test("a write that arrives wrong is written again, and after three times it ends", async () => {
    await Promise.all([[1, "Your reader is set up"], [Infinity, "The set-up was cut off"]].map(async ([times, end]) => {
      const chip = alone(), page = await ready(chip, [NEW]), receive = chip.receive.bind(chip);
      let wrong = 0;
      chip.receive = (bytes) => {
        receive(bytes);
        const last = chip.commands.at(-1);
        if (last?.op === DATA && chip.writing > 0x7b0000 && chip.writing <= 0x7c0000 && wrong < times && last !== chip.hurt) (chip.hurt = last), wrong++, (chip.flash[chip.writing - 1] ^= 1);
      };
      await begin(page);
      await has(page, end);
      assert.ok(wrong >= 1);
    }));
  });

  test("the page that cannot write restarts the reader after its backup, and offers no set-up", async () => {
    const chip = alone(), page = await normal.opened(chip, { releases: { "": [] } });
    await page.end();
    await giveOwn(page, 1, NEW);
    await toBackup(page);
    assert.ok(restarted(chip));
    assert.doesNotMatch(await page.run(text), /still connected/);
  });
});
