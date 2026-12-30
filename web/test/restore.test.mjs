// The restore from the built page that can write: what it takes, what it writes, and how a cut ends. The reader is a made chip.
// Build it first: `node web/build.mjs --untried --to web/build-untried`.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { after, before, test } from "node:test";
import { MARKS, another, described, holding } from "./made.mjs";
import { UNTRIED, buttons, harmless, made, opener, text } from "./opened.mjs";

const pages = opener(UNTRIED);
before(pages.begin);
after(pages.end);

const WAS = holding([described("one", "1.0"), null]), NOW = holding([described("two", "2.0"), described("three", "3.0")], [[1, 2]], "whole");
const ADDRESS = { 0x60007044: 0xab, 0x60007048: 0x0200 }, OURS = "02:00:00:00:00:ab"; // made up
const PIECE = 0x10000, BEGIN = 0x02, DATA = 0x03;
const sum = (kind, bytes) => createHash(kind).update(bytes).digest("hex");
const chipWith = (flash, more = {}) => {
  const chip = made({ flash: Buffer.from(flash), ...more });
  for (const [at, value] of Object.entries(ADDRESS)) chip.registers.set(Number(at), value);
  return chip;
};
const description = (flash, { mac = OURS, model = MARKS.model } = {}) =>
  `format = 1\nmodel = "${model}"\nchip = "ESP32-S3"\nrevision = "v0.2"\nmac = "${mac}"\ndate = "2027-01-31"\ncompared_with_chip_by_esptool = "a test"\nsha256 = "${sum("sha256", flash)}"\nmd5 = "${sum("md5", flash)}"\nbytes = ${flash.length}\n`;

/** Gives both files. Of the large one only what is not empty goes to the browser. */
const give = (page, flash, told = description(flash)) => {
  const full = [];
  for (let at = 0; at < flash.length; at += 0x1000) if (!flash.subarray(at, at + 0x1000).every((byte) => byte === 0xff)) full.push([at, flash.subarray(at, at + 0x1000).toString("base64")]);
  return page.run(`(() => {
    const flash = new Uint8Array(${flash.length}).fill(255), all = new DataTransfer(), input = document.querySelector("#step input[type=file]");
    for (const [at, bytes] of ${JSON.stringify(full)}) flash.set(Uint8Array.from(atob(bytes), (c) => c.charCodeAt(0)), at);
    all.items.add(new File([flash], "backup.bin"));
    all.items.add(new File([${JSON.stringify(told)}], "backup.bin.toml"));
    input.files = all.files;
    input.dispatchEvent(new Event("change"));
    return 0;
  })()`);
};
const click = (page, words) => page.press(`(b) => b.textContent === '${words}'`);
const has = async (page, words, ms = 60000) => assert.ok(await page.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await page.run(text));
const says = async (page, words) => assert.ok(await page.until(`${words}.test(${text})`, 20000), await page.run(text));
const type = async (page, words) => {
  await page.run(`(document.querySelector('#yes').value = ${JSON.stringify(words)}, 0)`);
  await click(page, "Restore");
};
const written = (chip) => chip.commands.filter(({ op }) => op === BEGIN).map(({ data }) => data.readUInt32LE(12));
/** The restart switches the watchdog on. Connecting only switches it off. */
const restarted = (chip) => chip.commands.some(({ op, data }) => op === 0x09 && data.readUInt32LE(0) === 0x60008098 && data.readUInt32LE(4) >>> 31 === 1);
const isWriting = ({ op }) => op === BEGIN || op === DATA;

async function atFiles(chip) {
  const page = await pages.opened(chip);
  await page.end();
  await click(page, "Restore a backup");
  await has(page, "Restore a backup");
  return page;
}

test("a backup is shown, and after the typed yes the reader has all of it", async () => {
  const chip = chipWith(NOW), page = await atFiles(chip);
  await give(page, WAS);
  await has(page, "This is what your reader gets");
  const plan = await page.run(text);
  assert.match(plan, /backup from 2027-01-31 is whole/);
  assert.match(plan, /First slotone1\.0.*Second slotEmpty/);
  assert.match(plan, /What came to your reader since 2027-01-31 is gone/);
  assert.match(plan, /Save a backup first/);
  harmless(chip);
  await type(page, "yes");
  await has(page, "Your backup is back");
  assert.match(await page.run(text), /take the cable off and press Power.*also told it to restart/);
  assert.ok(restarted(chip));
  assert.ok(chip.flash.equals(WAS), "the flash is not that of the backup");
  const differ = [];
  for (let at = 0; at < WAS.length; at += PIECE) if (!WAS.subarray(at, at + PIECE).equals(NOW.subarray(at, at + PIECE))) differ.push(at);
  assert.deepEqual(written(chip), differ, "only what differs, once, and in its order");
});

test("a cut is finished by the page opened anew, on a chip that goes on and on one that began again", async () => {
  await Promise.all([[0, false], [5, true], [9, false]].map(async ([nth, isNew]) => {
    const chip = chipWith(NOW), page = await atFiles(chip);
    await give(page, WAS);
    await has(page, "This is what your reader gets");
    let seen = 0;
    chip.silent = (op) => (chip.gone ||= op === DATA && seen++ === nth);
    await type(page, "YES");
    await has(page, "The restore was cut off");
    const said = await page.run(text);
    assert.match(said, /may not start now.*same two files.*Don't use your reader.*Only if the page then says.*take the cable off, press Power.*Don't use what starts/);
    assert.doesNotMatch(said, /told it to restart/);
    assert.ok(!restarted(chip));
    assert.ok(!chip.flash.equals(WAS));
    // A firmware ran in between, and wrote its settings. Or nobody touched it, and the stub still waits for the next block.
    Object.assign(chip, { gone: false, silent: () => false });
    if (isNew) Object.assign(chip, { stub: false }), chip.flash.write("changed", 0x9000, "latin1");
    const before = written(chip).length, again = await atFiles(chip);
    await give(again, WAS);
    await has(again, "This is what your reader gets");
    await type(again, "yes");
    await has(again, "Your backup is back");
    assert.ok(chip.flash.equals(WAS));
    assert.ok(written(chip).length > before);
  }));
});

test("a backup of another reader is not written, and nobody is told an address", async () => {
  const chip = chipWith(NOW), page = await atFiles(chip);
  await give(page, WAS, description(WAS, { mac: "02:00:00:00:00:ac" }));
  await has(page, "This is what your reader gets");
  await type(page, "yes");
  await has(page, "Nothing was restored");
  assert.doesNotMatch(await page.run(text), /told it to restart/, "an earlier restore may have been cut off");
  assert.match(await page.run(text), /seems frozen now.*take the cable off and press Power/);
  assert.ok(!restarted(chip));
  const said = await page.run(text);
  assert.match(said, /nothing was written to your reader.*This backup is from another reader/i);
  assert.doesNotMatch(said, /02:00/);
  assert.ok(chip.flash.equals(NOW) && !chip.commands.some(isWriting));
});

test("a reader that does not give its address gets nothing, and the page names the command line", async () => {
  const chip = chipWith(NOW), page = await atFiles(chip);
  await give(page, WAS);
  await has(page, "This is what your reader gets");
  chip.refuses = (op, data) => op === 0x0a && data.readUInt32LE(0) in ADDRESS;
  await type(page, "yes");
  await has(page, "Nothing was restored");
  assert.doesNotMatch(await page.run(text), /told it to restart/, "an earlier restore may have been cut off");
  assert.match(await page.run(text), /seems frozen now.*take the cable off and press Power/);
  assert.ok(!restarted(chip));
  assert.match(await page.run(text), /nothing was written to your reader.*command line can restore the same two files/);
  assert.ok(!chip.commands.some(isWriting) && chip.flash.equals(NOW));
});

test("what is no backup for it is refused, and so is any other word than yes", async () => {
  const chip = chipWith(NOW), page = await atFiles(chip), half = Buffer.from(NOW), changed = Buffer.from(WAS);
  half.fill(0xff, 0xf50000, 0xf51000);
  changed[0x20000] ^= 1;
  await give(page, half);
  await says(page, /made in the middle of an install/);
  await give(page, changed, description(WAS));
  await says(page, /changed after it was made/);
  await give(page, WAS, description(WAS, { model: "Another One" }));
  await has(page, "This is what your reader gets");
  assert.match(await page.run(text), /description says Another One, and you picked the/);
  await type(page, "ok");
  await says(page, /didn't type yes, so nothing was written/);
  await click(page, "Not now");
  await has(page, "Nothing was restored");
  assert.doesNotMatch(await page.run(text), /told it to restart/, "an earlier restore may have been cut off");
  assert.match(await page.run(text), /seems frozen now.*take the cable off and press Power/);
  assert.ok(!restarted(chip));
  assert.ok(!chip.commands.some(isWriting) && chip.flash.equals(NOW));
});

test("a piece that did not arrive is tried again, and one that never does ends it", async () => {
  for (const [times, title] of [[2, "Your backup is back"], [99, "The restore was cut off"]]) {
    const chip = chipWith(NOW), page = await atFiles(chip);
    await give(page, WAS);
    await has(page, "This is what your reader gets");
    let left = times;
    // The chip says yes to the block, and the flash holds something else.
    chip.refuses = (op, data) => {
      if (op === DATA && left > 0) left--, (data[16 + 100] ^= 1);
      return false;
    };
    await type(page, "yes");
    await has(page, title);
    assert.equal(chip.flash.equals(WAS), times === 2);
  }
});

test("a reader whose table or loader is damaged gets its backup", async () => {
  const noLoader = Buffer.from(WAS);
  noLoader.fill(0, 0, 0x1000);
  for (const [flash, entry] of [[another(), /doesn't look like.*backup of this very reader/], [noLoader, /Restore a backup/]]) {
    const chip = chipWith(flash), page = await pages.opened(chip);
    assert.match(await page.end(), entry);
    await click(page, "Restore a backup");
    await give(page, WAS);
    await has(page, "This is what your reader gets");
    await type(page, "yes");
    await has(page, "Your backup is back");
    assert.ok(chip.flash.equals(WAS));
  }
});

test("a locked reader is offered none", async () => {
  const page = await pages.opened(chipWith(NOW, { flags: 1 }));
  await page.end();
  assert.equal(await page.run(`${buttons}.some((b) => b.textContent === 'Restore a backup')`), false);
});

test("a damaged reader is let go without a restart", async () => {
  const chip = chipWith(another()), page = await pages.opened(chip);
  await page.end();
  await click(page, "Not now");
  await says(page, /take the cable off and press Power/);
  assert.ok(!restarted(chip));
});

test("a page for the public can't have the writes", () => {
  const { status, stdout, stderr } = spawnSync(process.execPath, [fileURLToPath(new URL("../build.mjs", import.meta.url)), "--public", "--untried"], { encoding: "utf8" });
  assert.notEqual(status, 0);
  assert.match(stdout + stderr, /nothing that was not tried on a reader/);
});

test("the other build has nothing that writes", async () => {
  const folder = join(UNTRIED, "../build"), files = readdirSync(folder, { recursive: true }).map(String);
  assert.ok(files.length > 20);
  assert.deepEqual(files.filter((file) => /(gate|writer|restore|restoring)\.js$/.test(file)), []);
  const plain = opener(folder), chip = chipWith(NOW);
  await plain.begin();
  try {
    const page = await plain.opened(chip);
    assert.doesNotMatch(await page.end(), /Restore a backup/);
    const rules = files.find((file) => file.endsWith("rules/rules.js")).replaceAll("\\", "/");
    assert.equal(await page.run(`import("./${rules}").then(({ Work, Plan }) => typeof Work + typeof Plan)`).catch(() => "refused"), "undefinedfunction");
    harmless(chip);
  } finally {
    await plain.end();
  }
});
