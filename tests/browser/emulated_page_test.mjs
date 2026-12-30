// The built page in a real browser, with an emulated chip on its port, next to what the command line's `check` says of the same chip:
//     node tests/browser/emulated_page_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu> --esptool <path to esptool 5.7 or later>
// Build first: `node build.mjs --trial` in web/, and `cargo build -p inkswitch --bins --example emulated_chip` in installer/. BROWSER names the browser. What it does not
// show: a USB port, and a reset or a restart over it. The port in the page is a stand-in that sends to this script: see web/test/port.mjs.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import net from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { serve } from "../../web/serve.mjs";
import { openBrowser } from "../../web/test/browser.mjs";
import { another, asSold, later } from "../../web/test/made.mjs";
import { standIn, wired } from "../../web/test/port.mjs";
import { chip } from "./emulated.mjs";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const esptool = process.argv[process.argv.indexOf("--esptool") + 1];
if (!process.argv.includes("--esptool")) { console.error("name esptool with --esptool"); process.exit(2); }
const inkswitch = here("../../installer/target/debug/inkswitch");
const folder = mkdtempSync(join(tmpdir(), "inkswitch-page-chip-"));
const text = "document.getElementById('step').textContent", buttons = "[...document.querySelectorAll('#step button')]";
let failed = 0;

/** What the page says at the end, with the chip's own answers. */
async function page(browser, number, then) {
  const socket = net.connect(number, "127.0.0.1").setNoDelay(true);
  await new Promise((done, wrong) => socket.once("connect", done).once("error", wrong));
  const wire = { receive: (bytes) => socket.write(bytes), send() {} };
  socket.on("data", (bytes) => wire.send(bytes));
  const server = await serve(here("../../web/build"), 0, undefined, wired(wire));
  try {
    const tab = await browser.open(`http://127.0.0.1:${server.address().port}/`, standIn({ "": [] }));
    assert.ok(await tab.until("document.documentElement.dataset.ready"));
    for (const which of ["!b.disabled", "!b.disabled && b.closest('[aria-labelledby=models]')", "b.textContent === 'Go on'", "b.classList.contains('alt')", "b.textContent === 'Connect the reader'"]) await tab.run(`${buttons}.find((b) => ${which}).click()`);
    assert.ok(await tab.until(`${buttons}.some((b) => ['Start again', 'Not now'].includes(b.textContent))`, 60000), await tab.run(text));
    const said = await tab.run(text);
    if (then) await then(tab);
    return said;
  } finally {
    server.closeAllConnections();
    server.close();
    socket.destroy();
  }
}

const command = (number) => new Promise((done) => execFile(here("../../installer/target/debug/examples/emulated_chip"), [String(number), "check", "--esptool", esptool], (error, out, err) => done({ code: error?.code ?? 0, said: out + err })));

// `check` only looks, so it notes a later version and ends well. The page is there to write, and stops.
const cases = [
  ["as sold", asSold(), /This fits/, 0, /./],
  ["another reader's table", another(), /doesn't look like.*partition table/, 2, /partition table/],
  ["a later version of inkswitch", later(), /Another version of inkswitch/, 0, /later version/],
];
const browser = await openBrowser();
for (const [name, flash, says, code, reason] of cases) {
  const began = Date.now();
  try {
    const file = join(folder, `${name.replace(/\W/g, "-")}.bin`), said = [];
    for (const run of [(number) => page(browser, number), command]) {
      writeFileSync(file, flash);
      const { port, end } = await chip(file);
      try { said.push(await run(port.number)); } finally { await end(); }
      assert.ok(readFileSync(file).equals(flash), "the flash of the chip was changed");
    }
    assert.match(said[0], says);
    assert.equal(said[1].code, code, said[1].said);
    assert.match(said[1].said, reason);
    if (process.env.SAY) console.log(said[0], '\n', said[1].said);
    console.log(`ok   ${name}: the page and the command line agree, ${((Date.now() - began) / 1000).toFixed(0)} s`);
  } catch (error) { failed++; console.log(`FAIL ${name}: ${error.stack}`); }
}

// The page saves a backup of the emulated chip, and the command line says whether it is one.
const began = Date.now();
try {
  const file = join(folder, "saved.bin"), flash = asSold(), backup = join(folder, "page.bin");
  writeFileSync(file, flash);
  const { port, end } = await chip(file);
  let saved;
  try {
    await page(browser, port.number, async (tab) => {
      await tab.run("(window.showDirectoryPicker = async () => (await navigator.storage.getDirectory()).getDirectoryHandle('backups', { create: true }), 0)");
      for (const words of ["Save a backup", "Choose a folder"]) await tab.run(`${buttons}.find((b) => b.textContent === '${words}').click()`);
      assert.ok(await tab.until("document.querySelector('#step h1').textContent === 'Your backup is saved'", 300000), await tab.run(text));
      saved = await tab.run(`(async () => {
        const all = {};
        for await (const [name, handle] of (await window.showDirectoryPicker()).entries()) {
          const bytes = await (await handle.getFile()).arrayBuffer();
          all[name.endsWith(".toml") ? "description" : "flash"] = name.endsWith(".toml") ? new TextDecoder().decode(bytes) : [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((b) => b.toString(16).padStart(2, "0")).join("");
        }
        return all;
      })()`);
    });
  } finally { await end(); }
  assert.ok(readFileSync(file).equals(flash), "the flash of the chip was changed");
  assert.equal(saved.flash, createHash("sha256").update(flash).digest("hex"), "the saved bytes are not the chip's");
  writeFileSync(backup, flash);
  writeFileSync(`${backup}.toml`, saved.description);
  const said = await new Promise((done) => execFile(inkswitch, ["check", "--backup", backup], (error, out, err) => done({ code: error?.code ?? 0, said: out + err })));
  assert.equal(said.code, 0, said.said);
  assert.match(said.said, /is the file that its description describes/);
  if (process.env.SAY) console.log(saved.description, said.said);
  console.log(`ok   a backup: saved by the page, and whole for the command line, ${((Date.now() - began) / 1000).toFixed(0)} s`);
} catch (error) { failed++; console.log(`FAIL a backup: ${error.stack}`); }
await browser.close();
rmSync(folder, { recursive: true });
process.exit(failed ? 1 : 0);
