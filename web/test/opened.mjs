// Opens the built page with a made chip on its port, and leads it to where a test begins.
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { serve } from "../serve.mjs";
import { openBrowser } from "./browser.mjs";
import { Chip } from "./chip.mjs";
import { FUSES, asSold } from "./made.mjs";
import { standIn, wired } from "./port.mjs";

/** The build that can write to a reader: `node web/build.mjs --untried --to web/build-untried`. */
export const UNTRIED = process.env.PAGE_UNTRIED ?? fileURLToPath(new URL("../build-untried", import.meta.url));
const folder = process.env.PAGE ?? fileURLToPath(new URL("../build", import.meta.url));
export const text = "document.getElementById('step').textContent";
export const buttons = "[...document.querySelectorAll('#step button')]";

export const made = (more = {}) => new Chip({ flash: asSold(), registers: FUSES, ...more });

/** With an address, 02:00:00:00:00:ab, which a write asks for. It is made up. */
export function owned(flash, more = {}) {
  const chip = made({ flash: Buffer.from(flash), ...more });
  for (const [at, value] of [[0x60007044, 0xab], [0x60007048, 0x0200]]) chip.registers.set(at, value);
  return chip;
}

/** Whether the page told the chip to restart, which switches the watchdog on. Connecting only switches it off. */
export const restarted = (chip) => chip.commands.some(({ op, data }) => op === 0x09 && data.readUInt32LE(0) === 0x60008098 && data.readUInt32LE(4) >>> 31 === 1);

/** One browser for a file of tests: `begin` and `end` are for its `before` and `after`. */
export function opener(build = folder) {
  const servers = [];
  let browser;
  return {
    begin: async () => void (browser = await openBrowser()),
    async end() {
      await browser?.close();
      for (const server of servers) server.closeAllConnections(), server.close();
    },
    async opened(chip, { releases = {}, more = "" } = {}) {
      const server = await serve(build, 0, undefined, wired(chip));
      servers.push(server);
      const page = await browser.open(`http://127.0.0.1:${server.address().port}/`, standIn(releases) + more);
      assert.ok(await page.until("document.documentElement.dataset.ready"));
      return { ...page, ...steps(page) };
    },
  };
}

/** What a test does on an open page, in the page's own words. */
export function steps(page) {
  const press = async (which) => {
    if (await page.run(`(() => { const b = ${buttons}.find(${which}), can = Boolean(b) && !b.disabled; b?.click(); return can; })()`)) return;
    assert.fail(`${which} on: ${await page.run(text)}`);
  };
  const pick = async () => {
    await press("(b) => b.closest('.tiles')"); // the brand
    await press("(b) => b.closest('[aria-labelledby=models]')");
    await press("(b) => b.textContent === 'Continue'");
  };
  const connect = async () => {
    await pick();
    await press("(b) => b.textContent === 'Connect'");
  };
  /** Connects, and gives what the page says once it looked: what is on the reader, or what stands in the way. */
  const end = async (ms = 30000) => {
    await connect();
    assert.ok(await page.until("!/^(Connect|Looking at) your reader$/.test(document.querySelector('#step h1')?.textContent)", ms), await page.run(text));
    return page.run(text);
  };
  /** Leaves with a button that leads to the first screen. */
  const leave = async (words = "Cancel") => {
    await press(`(b) => b.textContent === '${words}'`);
    assert.ok(await page.until(`/^Two firmwares/.test(${text})`, 10000), await page.run(text));
  };
  /** Follows a link that does something on this page. */
  const quiet = async (words) => assert.ok(await page.run(`(() => { const a = [...document.querySelectorAll('#step a.quiet')].find((a) => a.textContent === ${JSON.stringify(words)}); a?.click(); return Boolean(a); })()`), `${words} on: ${await page.run(text)}`);
  return { press, pick, connect, end, leave, quiet };
}

/** The box of a slot, 0 or 1: each of its texts. */
export const box = (page, i) => page.run(`[...document.querySelectorAll('.slot')[${i}].children].flatMap((part) => (part.className === 'actions' ? [...part.children] : [part])).map((part) => part.textContent)`);
/** Picks a firmware for a box, by the words on its card. */
export async function pickFor(page, i, name) {
  await page.press(`(b) => b.id === 'open-${i}'`);
  await page.press(`(b) => b.className === 'fw' && b.children[0].textContent === ${JSON.stringify(name)}`);
}
/** Picks a file of the owner's own for a box, and gives it. */
export async function giveOwn(page, i, bytes) {
  await pickFor(page, i, "A file of your own");
  await give(page, [["mine.bin", bytes]]);
  assert.ok(await page.until(`!document.querySelector('.drop')`, 20000), await page.run(text));
}

/** The browser's private file system stands in for the folder that an owner picks. */
export const FOLDER = `window.showDirectoryPicker = async () => (await navigator.storage.getDirectory()).getDirectoryHandle("backups", { create: true });`;

/** Types another name for the firmware in this row of the drawn menu. */
export const rename = (page, row, name) => page.run(`(() => { const field = document.querySelectorAll('.rename')[${row}]; field.focus(); field.value = ${JSON.stringify(name)}; field.dispatchEvent(new Event('input')); return 0; })()`);

/** Goes on from the choice, through the backup, to what follows it. The page was opened with `more: FOLDER`. */
export async function toBackup(page, ms = 120000) {
  await page.press("(b) => b.className === 'go' && b.closest('.actions')");
  await page.press("(b) => b.textContent === 'Choose a folder'");
  assert.ok(await page.until("document.querySelector('#step h1')?.textContent === 'Your backup is saved'", ms), await page.run(text));
}

/** The way there is a link where it is not the first thing to do, and else the button. */
export const toRestore = async (page) => page.run("(([...document.querySelectorAll('#step button, #step a')].find((one) => one.textContent === 'Restore a backup')).click(), 0)");

/** Gives files to the page, by name and bytes, as an owner picks or drops them. */
export const give = (page, files, how = "pick") =>
  page.run(`(() => {
    const all = new DataTransfer(), zone = document.querySelector("#step .drop");
    for (const [name, bytes] of ${JSON.stringify(files.map(([name, bytes]) => [name, bytes.toString("base64")]))}) all.items.add(new File([Uint8Array.from(atob(bytes), (c) => c.charCodeAt(0))], name));
    if (${how === "drop"}) return zone.dispatchEvent(new DragEvent("drop", { dataTransfer: all, bubbles: true, cancelable: true })), 0;
    const input = zone.querySelector("input");
    input.files = all.files;
    input.dispatchEvent(new Event("change"));
    return 0;
  })()`);

/** Nothing that writes the flash went out, no register but those named, and no question for what is the owner's, or for the reader's address. A backup asks for both. */
export function harmless(chip, { backup = false } = {}) {
  const word = (data, at) => data.readUInt32LE(at);
  for (const { op, data } of chip.commands) {
    assert.ok([0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0d, 0x14, 0xd2, ...(backup ? [0x13] : [])].includes(op), `command ${op.toString(16)}`);
    if (op === 0x09) assert.ok([0x60008098, 0x6000809c, 0x600080b0, 0x600080b4, 0x600080b8, 0x60002000, 0x60002018, 0x60002020, 0x60002028, 0x60002058].includes(word(data, 0)), word(data, 0).toString(16));
    if (backup) continue;
    if (op === 0x0a) assert.ok(![0x60007044, 0x60007048].includes(word(data, 0)), "the reader's address");
    // The settings, and all behind the slots, the menu and the record: files, and what a crash left.
    if (op === 0xd2) assert.ok(word(data, 0) + word(data, 4) <= 0x9000 || (word(data, 0) >= 0xe000 && word(data, 0) + word(data, 4) <= 0xfd0000), "what is the owner's");
  }
}
