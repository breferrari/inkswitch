// The set-up of the built page in a real browser, on an emulated chip, next to `inkswitch setup` with the same files and names:
//     node tests/browser/emulated_setup_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu> --esptool <path to esptool 5.7 or later>
// Build first: `node build.mjs --trial --untried --to build-untried` in web/, and `cargo build -p inkswitch --all-features --bins --example
// emulated_chip` in installer/. BROWSER names the browser, and ONLY=<words> runs the cases with these words. What it does not show: a USB
// port, a reset or a restart over it, and whether the made firmwares start. tests/emulator/setup.py shows that what these writes leave starts.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { openBrowser } from "../../web/test/browser.mjs";
import { described, holding } from "../../web/test/made.mjs";
import { giveOwn, newest, text, toRestore } from "../../web/test/opened.mjs";
import { chip } from "./emulated.mjs";
import { commandLine, page } from "./emulated_page.mjs";

const esptool = process.argv[process.argv.indexOf("--esptool") + 1];
if (!process.argv.includes("--esptool")) { console.error("name esptool with --esptool"); process.exit(2); }
const folder = mkdtempSync(join(tmpdir(), "inkswitch-setup-chip-"));
for (const image of ["bootloader/build/bootloader/bootloader.bin", "menu/build/inkswitch_menu.bin"]) copyFileSync(fileURLToPath(new URL(`../../${image}`, import.meta.url)), join(folder, image.split("/").at(-1)));
const ONE = described("one", "1.0", 0x30000), TWO = described("two", "2.0", 0x28000), NEW = [described("three", "3.0", 0x34000), described("four", "4.0", 0x24000)];
const SECTOR = 0x1000, BEGIN = 0x02, DATA = 0x03, TRIAL = { build: "build-untried" };
const differ = (one, other) => { let count = 0; for (let at = 0; at < one.length; at += SECTOR) if (!one.subarray(at, at + SECTOR).equals(other.subarray(at, at + SECTOR))) count++; return count; };
const click = (tab, words) => tab.press(`(b) => b.textContent.startsWith(${JSON.stringify(words)})`);
const has = async (tab, words, ms = 60000) => assert.ok(await tab.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await tab.run(text));

/** Gives a file of the owner's own for each of these boxes, and clicks once. Gives the names of the menu in `told`. */
const setUp = (files, end, told = {}) => async (tab) => {
  for (const [i, bytes] of files) await giveOwn(tab, i, bytes);
  told.names = await tab.run("[...document.querySelectorAll('.rename')].map((field) => field.value)");
  await tab.press("(b) => b.className === 'go'");
  await has(tab, end, 900000);
};

const browser = await openBrowser();
let failed = 0;
async function say(name, run) {
  if (process.env.ONLY && !name.includes(process.env.ONLY)) return;
  const began = Date.now(), open = [], used = [];
  const start = async (flash) => {
    const file = join(folder, `${name.replace(/\W/g, "-")}-${used.length}.chip`);
    writeFileSync(file, flash);
    used.push(file);
    const one = await chip(file);
    open.push(one);
    return { file, number: one.port.number, end: one.end };
  };
  try { console.log(`ok   ${name}: ${await run(start)}, ${((Date.now() - began) / 1000).toFixed(0)} s`); }
  catch (error) { failed++; console.log(`FAIL ${name}: ${error.stack}`); }
  finally { for (const one of open) await one.end(); for (const file of used) if (existsSync(file)) rmSync(file); }
}

const first = [[1, 2]], second = [[2, 2]];
// The slots of the reader, which one runs, whether inkswitch is there, the new files, and what each slot gets: a new file, or what is there.
const starts = [
  ["one firmware in the first slot", [ONE, null], first, null, [NEW[0]], ["keep", 0]],
  ["one firmware in the second slot", [null, TWO], second, null, [NEW[0]], [0, "keep"]],
  ["two, the first runs", [ONE, TWO], first, null, NEW, [0, 1]],
  ["two, the second runs", [ONE, TWO], second, null, [NEW[0]], [0, "keep"]],
  ["inkswitch, the first runs", [ONE, TWO], first, "whole", [NEW[0]], ["keep", 0]],
  ["inkswitch, the second runs", [ONE, TWO], second, "whole", [NEW[0]], [0, "keep"]],
];
const there = ["one", "two"], both = ["My firmware (first)", "My firmware (second)"]; // the names that the page gives
const cases = starts.map(([name, slots, states, ours, files, wanted]) => [name, async (start) => {
  const was = holding(slots, states, ours), told = {}, names = wanted.map((what, i) => (what === "keep" ? there[i] : files.length > 1 ? both[i] : "My firmware")), [mine, theirs] = await Promise.all([start(was), start(was)]);
  const args = ["setup", "--backup", `${theirs.file}.bin`, "--build", folder, "--esptool", esptool];
  for (const [i, slot] of ["first", "second"].entries()) {
    let what = wanted[i];
    if (what !== "keep") writeFileSync(what = `${theirs.file}.${slot}`, files[wanted[i]]);
    args.push(`--${slot}`, what, `--${slot}-name`, names[i]);
  }
  if (!wanted.includes("keep")) args.push("--start", "1");
  const [{ code, said }] = await Promise.all([commandLine(theirs.number, args, "yes\n"), page(browser, mine.number, setUp(wanted.flatMap((what, i) => (what === "keep" ? [] : [[i, files[what]]])), "Your reader is set up", told), TRIAL)]);
  assert.equal(code, 0, said);
  assert.deepEqual(told.names, names);
  const [ofPage, ofCommand] = [mine, theirs].map(({ file }) => readFileSync(file));
  assert.equal(differ(ofPage, ofCommand), 0);
  return `both leave the same 16 MB, and changed ${differ(ofPage, was)} sectors`;
}]);

/** The chip that still writes loses what comes meanwhile, so it is left alone until its flash rests. */
async function quiet(file) {
  for (let last; last !== (last = statSync(file).mtimeMs);) await new Promise((done) => setTimeout(done, 2000));
}
/** The two files of the backup as this browser has them in its own folder, given to the restore. */
const goBack = (flash) => async (tab) => {
  await toRestore(tab);
  const full = [];
  for (let at = 0; at < flash.length; at += SECTOR) if (!flash.subarray(at, at + SECTOR).every((byte) => byte === 0xff)) full.push([at, flash.subarray(at, at + SECTOR).toString("base64")]);
  await tab.run(`(async () => {
    const flash = new Uint8Array(${flash.length}).fill(255), all = new DataTransfer(), input = document.querySelector("#step input[type=file]");
    for (const [at, bytes] of ${JSON.stringify(full)}) flash.set(Uint8Array.from(atob(bytes), (c) => c.charCodeAt(0)), at);
    all.items.add(new File([flash], "a.bin")), all.items.add(new File([window.description], "a.bin.toml"));
    input.files = all.files;
    input.dispatchEvent(new Event("change"));
  })()`);
  await has(tab, "This is what your reader gets");
  await click(tab, "Restore");
  await has(tab, "Your backup is back", 300000);
};
/** Takes the cable out after the first block of the range that begins at `at`, once. `isOut()` says whether it is, and `plug()` puts it in again. */
function cutter(at) {
  let hit = false, gone = false, isOver = false;
  const sending = (bytes) => {
    if (gone) return null;
    if (isOver) return bytes;
    // A frame: 0xC0, then 0 and the command. Its address is behind three words of the begin, unless an escape moved it.
    if (bytes[0] === 0xc0 && bytes[1] === 0 && bytes[2] === BEGIN) hit = Buffer.from(bytes).toString("latin1").replaceAll("\xdb\xdc", "\xc0").replaceAll("\xdb\xdd", "\xdb").slice(21, 25) === Buffer.from(Uint32Array.of(at).buffer).toString("latin1");
    if (hit && bytes[0] === 0xc0 && bytes[1] === 0 && bytes[2] === DATA) return (gone = isOver = true), bytes.subarray(0, bytes.length >> 1);
    return bytes;
  };
  return { sending, plug: () => (gone = false) };
}
const cuts = [["the loader", [ONE, null], null, 0], ["the table", [ONE, null], null, 0x8000], ["the new firmware", [ONE, TWO], "whole", 0x7b0000], ["the record", [ONE, TWO], "whole", 0xfce000]];

// The page opened anew in the same browser goes on, and the command line does the same on another chip without a cut.
for (const [what, slots, ours, at] of cuts) cases.push([`a cut in ${what}, and on`, async (start) => {
  const was = holding(slots, first, ours), [mine, theirs] = await Promise.all([start(was), start(was)]), file = `${theirs.file}.second`, { sending, plug } = cutter(at);
  writeFileSync(file, NEW[0]);
  const args = ["setup", "--backup", `${theirs.file}.bin`, "--build", folder, "--esptool", esptool, "--first", "keep", "--first-name", "one", "--second", file, "--second-name", "My firmware"];
  let left;
  const [{ code, said }] = await Promise.all([commandLine(theirs.number, args, "yes\n"), page(browser, mine.number, async (tab) => {
    await setUp([[1, NEW[0]]], "The set-up was cut off")(tab);
    await quiet(mine.file);
    left = readFileSync(mine.file);
    plug();
    const other = await tab.anew();
    assert.match(await other.end(90000), /^The set-up was cut off.*Continue/);
    await click(other, "Continue");
    await has(other, "Your reader is set up", 300000);
  }, { ...TRIAL, sending })]);
  assert.equal(code, 0, said);
  const [ofPage, ofCommand] = [mine, theirs].map(({ file }) => readFileSync(file));
  assert.ok(differ(left, was) && differ(left, ofPage), "the cut was not in the middle");
  assert.equal(differ(ofPage, ofCommand), 0);
  return `${differ(left, ofPage)} sectors were missing, and both leave the same 16 MB`;
}]);

// The same cuts. Then a page in another browser brings the backup back.
for (const [what, slots, ours, at] of cuts) cases.push([`a cut in ${what}, and back`, async (start) => {
  const was = holding(slots, first, ours), reader = await start(was), { sending } = cutter(at);
  let description;
  await page(browser, reader.number, async (tab) => {
    await setUp([[1, NEW[0]]], "The set-up was cut off")(tab);
    const kept = await newest(tab);
    assert.equal(kept.flash, createHash("sha256").update(was).digest("hex"), "the kept backup is not what was on the chip");
    ({ description } = kept);
  }, { ...TRIAL, sending });
  await quiet(reader.file);
  const left = differ(readFileSync(reader.file), was);
  assert.ok(left, "the cut came before anything changed");
  await page(browser, reader.number, async (tab) => {
    await tab.run(`(window.description = ${JSON.stringify(description)}, 0)`);
    await goBack(was)(tab);
  }, TRIAL);
  assert.equal(differ(readFileSync(reader.file), was), 0);
  return `${left} sectors were not as before, and all are after the restore`;
}]);

// Two at once, and each has up to two chips: more of them would be slow for each other.
const line = cases.values();
await Promise.all([1, 2].map(async () => { for (const one of line) await say(...one); }));
await browser.close();
rmSync(folder, { recursive: true });
process.exit(failed ? 1 : 0);
