// The backup from the built page: that it asks nothing, where it goes, and what is no backup. The reader is a made chip.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { after, before, test } from "node:test";
import { described, holding } from "./made.mjs";
import { TAKEN, UNTRIED, harmless, made, opener, rename, text, toRestore } from "./opened.mjs";

const pages = opener(), writing = opener(UNTRIED);
before(() => Promise.all([pages.begin(), writing.begin()]));
after(() => Promise.all([pages.end(), writing.end()]));

const FLASH = holding([described("one", "1.0"), null]);
FLASH.write("a secret network", 0x9000, "latin1");
const SHA = createHash("sha256").update(FLASH).digest("hex");
const ADDRESS = { 0x60007044: 0xab, 0x60007048: 0x0200 }; // made up
const reader = async (more = {}) => {
  const chip = made({ flash: Buffer.from(FLASH), ...more });
  for (const [at, value] of Object.entries(ADDRESS)) chip.registers.set(Number(at), value);
  return chip;
};

/** `sums()` says what is in what was handed out, and `inside()` what the browser keeps. */
const LOOK = `${TAKEN}
  const module = window.module = (name) => import(new URL("../files/" + name, document.querySelector("script[type=module][src]").src));
  const sum = async (bytes) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((b) => b.toString(16).padStart(2, "0")).join("");
  window.inside = async () => { const { kept, take } = await module("kept.js"); return Promise.all((await kept()).map(async ({ id, ...told }) => { const { flash, description } = await take(id); return { ...told, sum: await sum(flash), description }; })); };
  window.sums = async () => { const { given } = await module("download.js"), all = {}; for (const [name, blob] of Object.entries(window.taken)) { const { flash, description } = await given([blob]); all[name] = { sum: flash && await sum(flash), description }; } return all; };
  window.fails = (kind, only = "") => { const real = FileSystemFileHandle.prototype.createWritable; FileSystemFileHandle.prototype.createWritable = async function () { const to = await real.call(this); if (only && this.name !== only) return to; return { write: async () => { throw new DOMException("made up", kind); }, abort: () => to.abort(), close: () => to.close() }; }; return () => (FileSystemFileHandle.prototype.createWritable = real); };`;

const click = (page, words) => page.press(`(b) => b.textContent === '${words}'`);
const has = async (page, words, ms = 60000) => assert.ok(await page.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await page.run(text));

/** On the screen with the button that begins. */
async function ready(chip, from = writing) {
  const page = await from.opened(chip, { releases: { "": [] }, more: LOOK });
  await page.end();
  await rename(page, 0, "Daily"); // a change that needs no file
  return page;
}

test("one click makes the backup, keeps it, hands it out, and nothing leaves the page meanwhile", async () => {
  const chip = await reader(), page = await ready(chip), asked = await page.run("window.did.asked.length");
  await page.run("performance.clearResourceTimings()");
  const sent = chip.commands.length;
  await click(page, "Change the names");
  await has(page, "Your reader is set up");
  assert.equal(await page.run("window.did.asked.length"), asked, "no other place is asked");
  assert.deepEqual(await page.run("performance.getEntriesByType('resource').map((one) => new URL(one.name).pathname).filter((path) => !path.startsWith('/port/')).map((path) => path.split('/').at(-1)).sort()"), ["bootloader.bin", "inkswitch_menu.bin"], "only inkswitch's own two images, from the page itself");
  const [kept, ...more] = await page.run("inside()"), out = await page.run("sums()"), [name] = Object.keys(out);
  assert.equal(more.length, 0);
  assert.match(name, /^[a-z0-9-]+-\d{4}-\d\d-\d\d\.zip$/);
  assert.deepEqual([kept.sum, kept.holds, out[name].sum], [SHA, "one 1.0", SHA]);
  assert.equal(kept.description, out[name].description);
  assert.match(kept.description, /mac = "02:00:00:00:00:ab"/);
  assert.match(kept.description, /compared_with_chip_by_esptool = "esptool-js \d+\.\d+\.\d+"/);
  const end = await page.run(text);
  assert.match(end, /in your downloads\. It holds your Wi-Fi passwords, so don't share it\. This browser keeps a copy too, until you delete it\./);
  assert.doesNotMatch(end, /02:00|00:ab/, "the address is shown");
  await page.run("(window.taken = {}, [...document.querySelectorAll('#step a')].find((a) => a.textContent.endsWith('.zip')).click(), 0)");
  assert.deepEqual(Object.keys(await page.run("window.taken")), [name], "its name gives it again");
  assert.ok(chip.commands.slice(sent).some(({ op }) => op === 0x13), "the chip's own checksum");
  const first = chip.commands.findIndex(({ op }) => op === 0x02), read = chip.commands.findLastIndex(({ op, data }) => op === 0x13 && data.readUInt32LE(4) === FLASH.length);
  assert.ok(read > sent && read < first, "the whole flash was compared before the first write");
});

test("the page that has no restore keeps nothing, and hands out the same file", async () => {
  const chip = await reader(), page = await ready(chip, pages);
  await click(page, "Change the names");
  await has(page, "Your backup is saved");
  const [out] = Object.values(await page.run("sums()"));
  assert.equal(out.sum, SHA);
  assert.deepEqual(await page.run("inside()"), []);
  assert.match(await page.run(text), /so don't share it\.Nothing was written to your reader.*told it to restart/);
  harmless(chip, { backup: true });
});

test("without room or leave there is no backup, no file, and the next try reads nothing again", async () => {
  for (const [kind, says] of [["QuotaExceededError", /no room for it\. Free some space/], ["NotAllowedError", /doesn't let the page keep files.*normal one/], ["InvalidStateError", /couldn't keep it/]]) {
    const chip = await reader(), page = await ready(chip);
    await page.run(`(window.mend = fails("${kind}"), 0)`);
    await click(page, "Change the names");
    await has(page, "The backup wasn't saved");
    assert.match(await page.run(text), says);
    assert.match(await page.run(text), /Nothing was written to your reader/);
    assert.deepEqual([await page.run("inside()"), await page.run("Object.keys(window.taken)")], [[], []]);
    const read = chip.commands.length;
    await page.run("(window.mend(), 0)");
    await click(page, "Try again");
    await has(page, "Your reader is set up");
    assert.equal((await page.run("inside()"))[0].sum, SHA);
    assert.ok(bytes(asked(chip.commands.slice(0, read))) >= FLASH.length && bytes(asked(chip.commands.slice(read))) < 0x100000, "the flash was read again");
  }
});

/** How much of the flash the chip was asked for in these commands, and whether the page read anything twice. */
const asked = (commands) => commands.filter(({ op }) => op === 0xd2).map(({ data }) => [data.readUInt32LE(0), data.readUInt32LE(4)]);
const bytes = (all) => all.reduce((sum, [, length]) => sum + length, 0);

test("the backup asks only for what the first look did not read", async () => {
  const chip = await reader(), page = await ready(chip, pages), before = chip.commands.length;
  await page.press("(b) => b.className === 'go'");
  await has(page, "Your backup is saved");
  const first = asked(chip.commands.slice(0, before)), rest = asked(chip.commands.slice(before));
  assert.ok(bytes(first) > 0x10000);
  for (const [at, length] of rest) for (const [from, size] of first) assert.ok(at + length <= from || at >= from + size, `0x${at.toString(16)} was read twice`);
  assert.equal(Object.values(await page.run("sums()"))[0].sum, SHA);
});

test("if the chip's checksum is another one then, all is read anew, and the backup has what is there now", async () => {
  const chip = await reader(), page = await ready(chip, pages), before = chip.commands.length;
  chip.flash[0x10100] ^= 1; // in the firmware that the first look read
  await page.press("(b) => b.className === 'go'");
  await has(page, "Your backup is saved");
  assert.ok(bytes(asked(chip.commands.slice(before))) > FLASH.length);
  assert.equal(Object.values(await page.run("sums()"))[0].sum, createHash("sha256").update(chip.flash).digest("hex"));
});

test("bytes that the chip does not have make no backup, and neither does a cable that comes out", async () => {
  const chip = await reader(), page = await ready(chip);
  chip.flash = Buffer.from(FLASH);
  chip.silent = (op) => { if (op === 0x13) chip.flash[0x9000] ^= 1; return false; }; // it changes between the read and the checksum
  await click(page, "Change the names");
  await has(page, "There is no backup");
  assert.match(await page.run(text), /another checksum/);

  const other = await reader(), cut = await ready(other);
  other.silent = (op) => (other.gone = op === 0xd2);
  await click(cut, "Change the names");
  await has(cut, "The connection ended");
  for (const one of [page, cut]) assert.deepEqual([await one.run("inside()"), await one.run("Object.keys(window.taken)")], [[], []]);
});

/** A page that can write, at its list of backups, with the one that the set-up before it made. The reader is as it was then. */
async function atList(chip) {
  const before = await ready(chip);
  await click(before, "Change the names");
  await has(before, "Your reader is set up");
  chip.flash = Buffer.from(FLASH);
  const page = await before.window();
  await page.end();
  await toRestore(page);
  await has(page, "Restore a backup");
  return page;
}

test("the kept one is in the list by its day and by what it holds, and is taken without a file", async () => {
  const chip = await reader(), page = await atList(chip);
  assert.match(await page.run(text), /^Restore a backupPick a backup of this .*Kept in this browser\d+ \w+ \d{4}, \d\d:\d\done 1\.0RestoreDeleteThey hold your Wi-Fi passwords\.Or a fileDrop it here, or Choose the fileBack$/);
  await click(page, "Restore");
  await has(page, "This is what your reader gets");
  assert.match(await page.run(text), /First slotone1\.0/);
});

const del = (page, where = "#step") => page.run(`([...document.querySelectorAll('${where} .kept a')].find((a) => a.textContent === 'Delete').click(), 0)`);
const undo = (page, where = "#step") => page.run(`([...document.querySelectorAll('${where} .kept a')].find((a) => a.textContent === 'Undo').click(), 0)`);
const row = (page, says, where = "#step") => page.until(`${says}.test(document.querySelector('${where} .kept li')?.textContent)`);

test("a deleted one is gone at once, Undo brings it back whole, and Back leads to where the owner came from", async () => {
  const page = await atList(await reader()), [was] = await page.run("inside()");
  await del(page);
  assert.ok(await row(page, "/^Deleted\\. Undo$/"));
  assert.deepEqual(await page.run("inside()"), [], "its bytes are gone");
  await undo(page);
  assert.ok(await row(page, "/one 1\\.0RestoreDelete$/"));
  assert.deepEqual(await page.run("inside()"), [was]);
  await click(page, "Restore");
  await has(page, "This is what your reader gets");
  await click(page, "Not now");
});

test("an Undo for which the browser has no room says so, and a deleted one stays away", async () => {
  const page = await atList(await reader());
  await del(page);
  assert.ok(await row(page, "/^Deleted/"));
  await page.run(`(fails("QuotaExceededError"), 0)`);
  await undo(page);
  assert.ok(await row(page, "/^Deleted\\. Your browser couldn't keep it\\.$/"));
  await click(page, "Back");
  await has(page, "This is on your reader");
  await toRestore(page);
  await has(page, "Restore a backup");
  assert.doesNotMatch(await page.run(text), /Deleted|Kept in this browser|passwords/);
});

test("without a reader the kept ones are under About, with Delete and Undo, and no word of them if there are none", async () => {
  const page = await writing.opened(await reader(), { releases: { "": [] }, more: LOOK });
  const foot = "document.querySelector('#foot details')", open = () => page.run(`(${foot}.open = true, 0)`), shut = () => page.run(`(${foot}.open = false, 0)`);
  await open();
  await page.run("inside()"); // the look of the page has the lock before this one
  assert.doesNotMatch(await page.run(`${foot}.textContent`), /Backups kept/);
  await shut();
  await page.run(`module("kept.js").then(({ keep }) => keep(new Uint8Array(9), "told", { at: 0, holds: "one 1.0" }))`);
  await open();
  assert.ok(await page.until(`/Backups kept in this browserA backupone 1\\.0Delete$/.test(${foot}.textContent)`), await page.run(`${foot}.textContent`));
  await del(page, "#foot");
  assert.ok(await row(page, "/^Deleted\\. Undo$/", "#foot"));
  await undo(page, "#foot");
  assert.ok(await row(page, "/one 1\\.0Delete$/", "#foot"));
  assert.equal((await page.run("inside()")).length, 1);
  await del(page, "#foot");
  assert.ok(await row(page, "/^Deleted/", "#foot"));
  await shut();
  await open();
  assert.ok(await page.until(`!/Backups kept/.test(${foot}.textContent)`));
});

test("one of another reader is in a group of its own, with Delete alone", async () => {
  const page = await atList(await reader());
  await click(page, "Back");
  await page.run(`(async () => { const { kept, take, keep } = await module("kept.js"), [{ id }] = await kept(), { flash, description } = await take(id); await keep(flash, description.replace("00:ab", "00:ac"), { at: 0, holds: "two 2.0" }); })()`);
  await toRestore(page);
  await has(page, "Restore a backup");
  assert.match(await page.run(text), /Kept in this browser.*one 1\.0RestoreDeleteFrom another reader.*two 2\.0DeleteThey hold your Wi-Fi passwords\.Or a file/);
  assert.doesNotMatch(await page.run(text), /02:00|00:ac/, "an address is shown");
  await page.run("([...document.querySelectorAll('#step .kept a')][1].click(), 0)");
  assert.ok(await page.until(`/From another reader(Deleted\\. Undo)/.test(${text})`), await page.run(text));
  assert.match(await page.run(text), /Kept in this browser.*one 1\.0RestoreDelete/);
});

test("a reader that doesn't answer hides no kept backup", async () => {
  const chip = await reader(), page = await atList(chip);
  await click(page, "Back");
  chip.gone = true;
  await toRestore(page);
  await has(page, "Restore a backup");
  assert.match(await page.run(text), /Kept in this browser.*one 1\.0RestoreDelete/);
  await del(page);
  assert.ok(await row(page, "/^Deleted/"), "it can still be deleted");
});

test("a flash without its description gets it again only if the reader still has the same", async () => {
  for (const [same, isPacked] of [[true, false], [true, true], [false, false]]) {
    const page = await atList(await reader());
    await page.run(`(async () => { const all = new Uint8Array(${FLASH.length}).fill(255); for (const [at, part] of ${JSON.stringify(parts(FLASH))}) all.set(Uint8Array.from(atob(part), (c) => c.charCodeAt(0)), at); all[0x9000] ^= ${same ? 0 : 1};
      const files = new DataTransfer(), input = document.querySelector("#step input[type=file]"); ${isPacked ? `const { packed } = await module("archive.js"), whole = new Blob(packed("old", all, "").parts); files.items.add(new File([whole], "renamed.zip"));` : `files.items.add(new File([all], "old.bin"));`} input.files = files.files; input.dispatchEvent(new Event("change")); })()`);
    if (!same) {
      assert.ok(await page.until(`/without its description, and it is not what is on your reader/.test(${text})`, 30000), await page.run(text));
      continue;
    }
    await has(page, "The description is back");
    await click(page, "Download the description");
    assert.match(await page.run("window.taken['old.bin.toml'].text()"), /mac = "02:00:00:00:00:ab"/);
  }
});

/** The sectors that are not erased. */
function parts(flash) {
  const all = [];
  for (let at = 0; at < flash.length; at += 0x1000) {
    const sector = flash.subarray(at, at + 0x1000);
    if (sector.some((byte) => byte !== 0xff)) all.push([at, sector.toString("base64")]);
  }
  return all;
}
