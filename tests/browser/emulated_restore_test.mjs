// The restore of the built page in a real browser, on an emulated chip, next to the command line's own restore of the same backup:
//     node tests/browser/emulated_restore_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu> --esptool <path to esptool 5.7 or later>
// Build first: `node build.mjs --trial --untried --to build-untried` in web/, and `cargo build -p inkswitch --bins --example emulated_chip` in
// installer/. BROWSER names the browser, and ONLY=<words> runs the cases with these words. What it does not show: a USB port, a reset or a
// restart over it, and what a cut leaves in the flash of a reader.
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { openBrowser } from "../../web/test/browser.mjs";
import { described, holding } from "../../web/test/made.mjs";
import { chip } from "./emulated.mjs";
import { buttons, commandLine, page, text } from "./emulated_page.mjs";

const esptool = process.argv[process.argv.indexOf("--esptool") + 1];
if (!process.argv.includes("--esptool")) { console.error("name esptool with --esptool"); process.exit(2); }
const folder = mkdtempSync(join(tmpdir(), "inkswitch-restore-chip-"));
const WAS = holding([described("one", "1.0", 0x30000), null]), NOW = holding([described("two", "2.0", 0x28000), described("three", "3.0")], [[1, 2]], "whole");
const SECTOR = 0x1000, DATA = 0x03;
const ANSWER = 10; // The most bytes of the page's answer to a packet: a count of four, escaped, between two marks. It can begin like a block.
const title = (words) => `document.querySelector('#step h1')?.textContent === '${words}'`;
const differ = (one, other) => { let count = 0; for (let at = 0; at < one.length; at += SECTOR) if (!one.subarray(at, at + SECTOR).equals(other.subarray(at, at + SECTOR))) count++; return count; };

/** The chip that still writes loses what comes meanwhile, so it is left alone until its flash rests. */
async function quiet(file) {
  for (let last; last !== (last = statSync(file).mtimeMs);) await new Promise((done) => setTimeout(done, 2000));
}

/** Gives both files of the backup, and types yes. */
const restore = (words, { flash, description }) => async (tab) => {
  await tab.run(`${buttons}.find((b) => b.textContent === 'Restore a backup').click()`);
  const full = [];
  for (let at = 0; at < flash.length; at += SECTOR) if (!flash.subarray(at, at + SECTOR).every((byte) => byte === 0xff)) full.push([at, flash.subarray(at, at + SECTOR).toString("base64")]);
  await tab.run(`(() => {
    const flash = new Uint8Array(${flash.length}).fill(255), all = new DataTransfer(), input = document.querySelector("#step input[type=file]");
    for (const [at, bytes] of ${JSON.stringify(full)}) flash.set(Uint8Array.from(atob(bytes), (c) => c.charCodeAt(0)), at);
    all.items.add(new File([flash], "a.bin")), all.items.add(new File([${JSON.stringify(description)}], "a.bin.toml"));
    input.files = all.files;
    input.dispatchEvent(new Event("change"));
  })()`);
  assert.ok(await tab.until(title("This is what your reader gets"), 60000), await tab.run(text));
  await tab.run("(document.querySelector('#yes').value = 'yes', 0)");
  await tab.run(`${buttons}.find((b) => b.textContent === 'Restore').click()`);
  assert.ok(await tab.until(title(words), 300000), await tab.run(text));
};

/** The backup that a side makes of a chip with this flash. */
async function savedByCommandLine(name) {
  const file = join(folder, `${name}.chip`), backup = join(folder, `${name}.bin`);
  writeFileSync(file, WAS);
  const { port, end } = await chip(file);
  try {
    const { code, said } = await commandLine(port.number, ["backup", backup, "--esptool", esptool]);
    assert.equal(code, 0, said);
  } finally { await end(); }
  return { flash: readFileSync(backup), description: readFileSync(`${backup}.toml`, "utf8"), backup };
}
async function savedByPage(browser, name) {
  const file = join(folder, `${name}.chip`);
  writeFileSync(file, WAS);
  const { port, end } = await chip(file);
  let description;
  try {
    await page(browser, port.number, async (tab) => {
      await tab.run("(window.showDirectoryPicker = async () => (await navigator.storage.getDirectory()).getDirectoryHandle('backups', { create: true }), 0)");
      for (const words of ["Save a backup", "Choose a folder"]) await tab.run(`${buttons}.find((b) => b.textContent === '${words}').click()`);
      assert.ok(await tab.until(title("Your backup is saved"), 300000), await tab.run(text));
      description = await tab.run("(async () => { for await (const [name, handle] of (await window.showDirectoryPicker()).entries()) if (name.endsWith('.toml')) return (await handle.getFile()).text(); })()");
    }, { build: "build-untried" });
  } finally { await end(); }
  return { flash: WAS, description };
}

const browser = await openBrowser();
let failed = 0;
async function say(name, run) {
  if (process.env.ONLY && !name.includes(process.env.ONLY)) return;
  const began = Date.now(), open = [], file = join(folder, `${name.replace(/\W/g, "-")}.bin`);
  const start = async (flash) => { if (flash) writeFileSync(file, flash); const one = await chip(file); open.push(one); return one; };
  try { console.log(`ok   ${name}: ${await run({ file, start })}, ${((Date.now() - began) / 1000).toFixed(0)} s`); }
  catch (error) { failed++; console.log(`FAIL ${name}: ${error.stack}`); }
  finally { for (const one of open) await one.end(); if (existsSync(file)) rmSync(file); }
}

const [ofCommand, ofPage] = await Promise.all([savedByCommandLine("command"), savedByPage(browser, "page")]);
assert.ok(ofCommand.flash.equals(WAS));
const there = (number, words, backup, more) => page(browser, number, restore(words, backup), { build: "build-untried", ...more });

const cases = [];
for (const [who, backup] of [["the command line", ofCommand], ["the page", ofPage]]) cases.push([`a backup of ${who}`, async ({ file, start }) => {
  const { port } = await start(NOW);
  await there(port.number, "Your backup is back", backup);
  assert.equal(differ(readFileSync(file), WAS), 0);
  return `${differ(NOW, WAS)} sectors differed, and none does`;
}]);
cases.push(["the command line's restore of the same", async ({ file, start }) => {
  const { port } = await start(NOW);
  const { code, said } = await commandLine(port.number, ["restore", ofCommand.backup, "--esptool", esptool], "yes\n");
  assert.equal(code, 0, said);
  assert.equal(differ(readFileSync(file), WAS), 0);
  return "it leaves the same 16 MB";
}]);
cases.push(["a damaged loader", async ({ file, start }) => {
  const broken = Buffer.from(NOW);
  broken.fill(0, 0, 0x1000);
  const { port } = await start(broken);
  await there(port.number, "Your backup is back", ofPage);
  assert.equal(differ(readFileSync(file), WAS), 0);
  return "the loader is that of the backup";
}]);
// Cut at a block of the write, which is sent whole, by half or not at all. Then the page is opened anew.
for (const [what, nth, part] of [["in the first piece, half a packet", 1, 0.5], ["in a firmware, after a block", 9, 1], ["in a firmware, before a block", 12, 0]]) for (const way of ["the chip goes on", "the chip starts again"]) cases.push([`a cut ${what}, ${way}`, async ({ file, start }) => {
  const first = await start(NOW);
  let seen = 0, gone = false;
  const sending = (bytes) => {
    if (gone) return null;
    if (bytes.length <= ANSWER || bytes[0] !== 0xc0 || bytes[1] !== 0 || bytes[2] !== DATA || seen++ < nth) return bytes;
    gone = true;
    return bytes.subarray(0, Math.floor(bytes.length * part));
  };
  await there(first.port.number, "The restore was cut off", ofPage, { sending });
  await quiet(file);
  const left = differ(readFileSync(file), WAS);
  assert.ok(left, "the cut came after the write");
  let { port } = first;
  if (way === "the chip starts again") {
    await first.end();
    const changed = readFileSync(file);
    changed.write("a firmware ran in between", 0x9000, "latin1");
    ({ port } = await start(changed));
  }
  await there(port.number, "Your backup is back", ofPage);
  assert.equal(differ(readFileSync(file), WAS), 0);
  return `${left} sectors were not right, and all are after the second visit`;
}]);

// Three chips at once: more of them would be slow for each other.
const line = cases.values();
await Promise.all([1, 2, 3].map(async () => { for (const one of line) await say(...one); }));
await browser.close();
rmSync(folder, { recursive: true });
process.exit(failed ? 1 : 0);
