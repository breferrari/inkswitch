// Writes to the flash of an emulated chip with the page's own module, without a browser, and cuts it off in the middle:
//     node tests/browser/emulated_write_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu>      after `npm ci --ignore-scripts` in that folder
// What it does not show: a browser, a cable, a reset over USB, and how long the flash of a reader takes to erase and what a cut leaves there.
import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as library from "esptool-js";
import { Port, chip } from "./emulated.mjs";
import { FLASH, MARK, MARK_AT, SECTOR } from "./gate.js";
import { Writer } from "./writer.js";

const folder = mkdtempSync(join(tmpdir(), "inkswitch-write-"));
const before = randomBytes(FLASH); // so a byte beside a write that changes is seen
before.set(MARK, MARK_AT);

/** With the head of an image: the library would change it at 0x0. */
const image = size => { const bytes = randomBytes(size); bytes.set([0xe9, 3, 0, 0x1f]); return bytes; };
const PARTS = {
  loader: { at: 0, bytes: image(0x7000) }, table: { at: 0x8000, bytes: randomBytes(SECTOR) }, app: { at: 0x10000, bytes: image(0x48000) },
  menu: { at: 0xf50000, bytes: image(0x11000) }, last: { at: FLASH - SECTOR, bytes: randomBytes(SECTOR) },
};
const wanted = parts => { const flash = Buffer.from(before); for (const { at, bytes } of parts) flash.set(bytes, at); return flash; };
const near = (file, flash) => { const found = readFileSync(file), other = []; for (let at = 0; at < FLASH; at += SECTOR) if (!found.subarray(at, at + SECTOR).equals(flash.subarray(at, at + SECTOR))) other.push(at.toString(16)); return other; };
const equal = (file, flash, what) => assert.deepEqual(near(file, flash), [], what);
let failed = 0, count = 0;

async function say(name, run) {
  if (process.env.ONLY && !name.includes(process.env.ONLY)) return;
  const began = Date.now(), file = join(folder, `${count++}.bin`), open = [];
  writeFileSync(file, before);
  const start = async () => { const one = await chip(file); open.push(one); return one; };
  const writer = (port, parts) => { const one = new Writer(library, port, parts, { reset: "no_reset" }); open.push({ port, end: () => one.close().catch(() => {}) }); return one; };
  try { console.log(`ok   ${name}: ${await run({ file, start, writer })}, ${((Date.now() - began) / 1000).toFixed(0)} s`); }
  catch (error) { failed++; console.log(`FAIL ${name}: ${error.stack}`); }
  finally { for (const one of open.reverse()) { await one.end(); one.port.socket?.destroy(); } rmSync(file); }
}

await say("every part", async ({ file, start, writer }) => {
  const { port } = await start(), parts = Object.values(PARTS), one = writer(port, parts);
  await one.connect();
  await one.write();
  equal(file, wanted(parts), "a sector is not as wanted");
  const pieces = one.written.length;
  await one.write();
  assert.equal(one.written.length, pieces, "written again without a need");
  return `${pieces} pieces, and all 16 MB are as wanted, to the byte`;
});

await say("a flash without the mark", async ({ file, start, writer }) => {
  const bare = Buffer.from(before); bare[MARK_AT + 100] ^= 1;
  writeFileSync(file, bare);
  const { port } = await start(), one = writer(port, [PARTS.app]);
  await assert.rejects(one.connect(), /no mark/);
  await assert.rejects(one.write(), /refused/);
  equal(file, bare, "something was written");
  return "nothing is written";
});

/** The chip still writes its last block. What comes over its serial line meanwhile fills a buffer of 128 bytes, and past that it never answers again. */
async function quiet(file) {
  for (let last; last !== (last = statSync(file).mtimeMs);) await new Promise(done => setTimeout(done, 2000));
}

/** Cuts at a packet of the write: all of it is sent or half, and then the chip or the connection is gone. */
const CUTS = {
  "after the begin": { code: 0x02, nth: 0, part: 1 }, "in a block": { code: 0x03, nth: 1, part: 0.5 }, "after a block": { code: 0x03, nth: 1, part: 1 }, "between two pieces": { code: 0x02, nth: 1, part: 0 },
};
for (const [what, cut] of Object.entries(CUTS)) for (const [name, part] of Object.entries(PARTS)) for (const way of ["the chip starts again", "the chip goes on"]) {
  const blocks = part.bytes.length % 0x4000 && part.bytes.length < 0x10000 ? part.bytes.length / SECTOR : Math.ceil(part.bytes.length / 0x4000);
  if ((cut.code === 3 && blocks < 2) || (what === "between two pieces" && part.bytes.length <= 0x10000)) continue;
  await say(`cut ${what}, ${name}, ${way}`, async ({ file, start, writer }) => {
    const first = await start(), one = writer(first.port, [part]);
    await one.connect();
    let seen = 0, gone;
    first.port.sending = bytes => {
      if (gone) return new Uint8Array(0);
      if (bytes[0] !== 0xc0 || bytes[1] !== 0 || bytes[2] !== cut.code || seen++ < cut.nth) return bytes;
      gone = new Promise(done => setTimeout(async () => { if (way === "the chip starts again") await first.end(); first.port.socket.destroy(); done(); }, 3));
      return bytes.subarray(0, Math.floor(bytes.length * cut.part));
    };
    await assert.rejects(one.write());
    await gone;
    const left = near(file, wanted([part])).length;
    assert.ok(left, "the cut came after the write");
    let port;
    if (way === "the chip starts again") ({ port } = await start());
    else { await quiet(file); port = new Port(first.port.number); }
    const two = writer(port, [part]);
    await two.connect();
    await two.write();
    equal(file, wanted([part]), "a sector is not as wanted");
    return `${left} sectors were not as wanted, and all are after the second run`;
  });
}
rmSync(folder, { recursive: true });
process.exit(failed ? 1 : 0);
