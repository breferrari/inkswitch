// The set-up of the built page in a real browser, on an emulated chip, next to `inkswitch setup` with the same files and names:
//     node tests/browser/emulated_setup_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu> --esptool <path to esptool 5.7 or later>
// Build first: `node build.mjs --trial --untried --to build-untried` in web/, and `cargo build -p inkswitch --all-features --bins --example
// emulated_chip` in installer/. BROWSER names the browser, and ONLY=<words> runs the cases with these words. What it does not show: a USB
// port, a reset or a restart over it, and whether the made firmwares start. tests/emulator/setup.py shows that what these writes leave starts.
import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { openBrowser } from "../../web/test/browser.mjs";
import { described, holding } from "../../web/test/made.mjs";
import { FOLDER, give } from "../../web/test/opened.mjs";
import { chip } from "./emulated.mjs";
import { buttons, commandLine, page, text } from "./emulated_page.mjs";

const esptool = process.argv[process.argv.indexOf("--esptool") + 1];
if (!process.argv.includes("--esptool")) { console.error("name esptool with --esptool"); process.exit(2); }
const folder = mkdtempSync(join(tmpdir(), "inkswitch-setup-chip-"));
for (const image of ["bootloader/build/bootloader/bootloader.bin", "menu/build/inkswitch_menu.bin"]) copyFileSync(fileURLToPath(new URL(`../../${image}`, import.meta.url)), join(folder, image.split("/").at(-1)));
const ONE = described("one", "1.0", 0x30000), TWO = described("two", "2.0", 0x28000), NEW = [described("three", "3.0", 0x34000), described("four", "4.0", 0x24000)];
const SECTOR = 0x1000, BEGIN = 0x02, DATA = 0x03, TRIAL = { build: "build-untried" };
const differ = (one, other) => { let count = 0; for (let at = 0; at < one.length; at += SECTOR) if (!one.subarray(at, at + SECTOR).equals(other.subarray(at, at + SECTOR))) count++; return count; };
const press = async (tab, which) => assert.ok(await tab.run(`(() => { const b = ${buttons}.find((b) => !b.disabled && ${which}); b?.click(); return Boolean(b); })()`), `${which}: ${await tab.run(text)}`);
const click = (tab, words) => press(tab, `b.textContent.startsWith(${JSON.stringify(words)})`);
const has = async (tab, words, ms = 60000) => assert.ok(await tab.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms), await tab.run(text));

/** Saves a backup, gives the files and types yes. `goes` is the firmware that goes. Gives the names in `told`. */
const setUp = (files, goes, end, told = {}) => async (tab) => {
  await tab.run(`(${FOLDER.replace(/;$/, "")}, 0)`);
  await click(tab, "Save a backup");
  await click(tab, "Choose a folder");
  await has(tab, "Your backup is saved", 300000);
  await click(tab, "Choose the firmwares");
  await press(tab, `b.className === 'many' && b.children[0].textContent === '${files.length}'`);
  if (goes) await click(tab, goes);
  for (const name of ["A file of your own", "Another file of your own"].slice(0, files.length)) await click(tab, name);
  await click(tab, "Go on");
  for (const [i, bytes] of files.entries()) {
    await give({ run: tab.run }, [[`${i}.bin`, bytes]]);
    assert.ok(await tab.until(`/${i}\\.bin/.test(${text})`, 20000));
    if (await tab.run(`${buttons}.some((b) => b.closest('.note') && b.textContent === 'A file of your own')`)) await press(tab, "b.closest('.note') && b.textContent === 'A file of your own'");
  }
  await click(tab, "Go on");
  await has(tab, "The files fit your reader");
  told.names = await tab.run("[0, 1].map((i) => document.getElementById(`name-${i}`).value)");
  await click(tab, "Show me the list");
  await has(tab, "This is what your reader gets");
  await tab.run("(document.getElementById('yes').value = 'yes', 0)");
  await click(tab, "Set up my reader");
  await has(tab, end, 300000);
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
// The slots of the reader, which one runs, whether inkswitch is there, the new files, what goes, and what each slot gets: a new file, or what is there.
const starts = [
  ["one firmware in the first slot", [ONE, null], first, null, [NEW[0]], null, ["keep", 0]],
  ["one firmware in the second slot", [null, TWO], second, null, [NEW[0]], null, [0, "keep"]],
  ["two, the first runs", [ONE, TWO], first, null, NEW, null, [0, 1]],
  ["two, the second runs", [ONE, TWO], second, null, [NEW[0]], "one", [0, "keep"]],
  ["inkswitch, the first runs", [ONE, TWO], first, "whole", [NEW[0]], "two", ["keep", 0]],
  ["inkswitch, the second runs", [ONE, TWO], second, "whole", [NEW[0]], "one", [0, "keep"]],
];
const called = [["one", "two"], ["three", "four"]]; // the names that the page suggests
const cases = starts.map(([name, slots, states, ours, files, goes, wanted]) => [name, async (start) => {
  const was = holding(slots, states, ours), told = {}, names = wanted.map((what, i) => (what === "keep" ? called[0][i] : called[1][what])), [mine, theirs] = await Promise.all([start(was), start(was)]);
  const args = ["setup", "--backup", `${theirs.file}.bin`, "--build", folder, "--esptool", esptool];
  for (const [i, slot] of ["first", "second"].entries()) {
    let what = wanted[i];
    if (what !== "keep") writeFileSync(what = `${theirs.file}.${slot}`, files[wanted[i]]);
    args.push(`--${slot}`, what, `--${slot}-name`, names[i]);
  }
  if (!wanted.includes("keep")) args.push("--start", "1");
  const [{ code, said }] = await Promise.all([commandLine(theirs.number, args, "yes\n"), page(browser, mine.number, setUp(files, goes, "Your reader is set up", told), TRIAL)]);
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
  await click(tab, "Restore a backup");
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
  await tab.run("(document.querySelector('#yes').value = 'yes', 0)");
  await click(tab, "Restore");
  await has(tab, "Your backup is back", 300000);
};
// Cut after the first block of the nth range that is written. Then the page is opened anew and brings the backup back.
for (const [what, slots, ours, goes, at] of [["the new firmware", [ONE, TWO], "whole", "two", 0x7b0000], ["the loader", [ONE, null], null, null, 0], ["the table", [ONE, null], null, null, 0x8000], ["the record", [ONE, TWO], "whole", "two", 0xfce000]]) cases.push([`a cut in ${what}, and back`, async (start) => {
  const was = holding(slots, first, ours), reader = await start(was);
  let hit = false, gone = false, description;
  const sending = (bytes) => {
    if (gone) return null;
    // A frame: 0xC0, then 0 and the command. Its address is behind three words of the begin, unless an escape moved it.
    if (bytes[0] === 0xc0 && bytes[1] === 0 && bytes[2] === BEGIN) hit = Buffer.from(bytes).toString("latin1").replaceAll("\xdb\xdc", "\xc0").replaceAll("\xdb\xdd", "\xdb").slice(21, 25) === Buffer.from(Uint32Array.of(at).buffer).toString("latin1");
    if (hit && bytes[0] === 0xc0 && bytes[1] === 0 && bytes[2] === DATA) return (gone = true), bytes.subarray(0, bytes.length >> 1);
    return bytes;
  };
  await page(browser, reader.number, async (tab) => {
    await setUp([NEW[0]], goes, "The set-up was cut off")(tab);
    description = await tab.run("(async () => { for await (const [name, handle] of (await window.showDirectoryPicker()).entries()) if (name.endsWith('.toml')) return (await handle.getFile()).text(); })()");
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
