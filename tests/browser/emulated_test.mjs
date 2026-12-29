// Reads the flash of an emulated chip with the page's own module, without a browser:
//     node tests/browser/emulated_test.mjs --qemu <path to qemu-system-xtensa of eink-qemu>      after `npm ci --ignore-scripts` in that folder
// The chip is in download mode behind a socket on this computer, so no USB port is opened. What it does not show: a browser,
// which has a buffer of its own that may lose bytes, and a reset or a restart over USB.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import net from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as library from "esptool-js";
import { Reader } from "./reader.js";

const qemu = process.argv[process.argv.indexOf("--qemu") + 1], SIZE = 0x1000000;
if (!process.argv.includes("--qemu") || !qemu) { console.error("name the emulator with --qemu"); process.exit(2); }
const sleep = ms => new Promise(done => setTimeout(done, ms));

/** A port as a browser gives it, over a socket. `harm` may change what arrives. */
class Port {
  constructor(number) { this.number = number; this.harm = bytes => bytes; this.arrived = 0; }
  getInfo() { return {}; }
  async setSignals() {}
  async open() {
    const socket = this.socket ??= await new Promise((done, failed) => {
      const socket = net.connect(this.number, "127.0.0.1", () => done(socket)).on("error", failed);
    });
    socket.setNoDelay(true).removeAllListeners("data");
    this.readable = new ReadableStream({
      start: stream => {
        socket.on("data", bytes => { this.arrived += bytes.length; bytes = this.harm(bytes); if (bytes?.length) try { stream.enqueue(new Uint8Array(bytes)); } catch {} });
        this.gone = () => { try { stream.error(new DOMException("The device has been lost.", "NetworkError")); } catch {} };
        socket.once("close", () => { this.gone(); this.readable = this.writable = null; });
      },
    });
    this.writable = new WritableStream({ write: bytes => new Promise((done, failed) => socket.write(bytes, error => error ? failed(error) : done())) });
  }
  async close() { this.readable = this.writable = null; }
}

async function chip(file) {
  const free = await new Promise(done => { const server = net.createServer().listen(0, "127.0.0.1", () => { const { port } = server.address(); server.close(() => done(port)); }); });
  const child = spawn(qemu, ["-machine", "x4pro", "-display", "none", "-nic", "none", "-global", "driver=esp32s3.gpio,property=strap_mode,value=0x07",
    "-drive", `file=${file},if=mtd,format=raw`, "-serial", `tcp:127.0.0.1:${free},server=on,wait=off`], { stdio: "ignore" });
  await sleep(1500);
  return { port: new Port(free), end: () => new Promise(done => { child.once("exit", done); child.kill("SIGKILL"); }) };
}

const folder = mkdtempSync(join(tmpdir(), "inkswitch-browser-")), file = join(folder, "flash.bin");
// Pieces that are erased, that count, and that are by chance, up to the last byte.
const flash = Buffer.alloc(SIZE, 0xff);
randomBytes(0x500000).copy(flash, 0x10000);
for (let at = 0x800000; at < 0x900000; at += 4) flash.writeUInt32LE(at, at);
flash.fill(0xc0, 0x900000, 0x940000); flash.fill(0xdb, 0x940000, 0x980000); // each of these takes two bytes on the cable
randomBytes(0x20000).copy(flash, SIZE - 0x20000);
writeFileSync(file, flash);
let failed = 0;

async function say(name, run) {
  const began = Date.now(), { port, end } = await chip(file);
  let reader;
  try {
    const note = await run(port, options => (reader = new Reader(library, port, { reset: "no_reset", ...options })));
    assert.ok(readFileSync(file).equals(flash), "the flash of the chip was changed");
    console.log(`ok   ${name}: ${note}, ${((Date.now() - began) / 1000).toFixed(0)} s`);
  } catch (error) { failed++; console.log(`FAIL ${name}: ${error.stack}`); }
  finally { await end(); await reader?.close().catch(() => {}); port.socket?.destroy(); }
}
const same = (read, size = SIZE) => assert.ok(Buffer.from(read).equals(flash.subarray(0, size)), "the bytes are not those of the flash");

for (const way of (process.env.WAYS ?? "library small").split(" ")) {
  if (!process.env.SHORT) await say(`the whole flash, ${way}`, async (port, make) => {
    const reader = make({ way });
    await reader.connect();
    const read = await reader.read(SIZE);
    same(read);
    assert.equal(await reader.md5(SIZE), createHash("md5").update(read).digest("hex"));
    assert.equal(reader.failures.length, 0);
    return "equal, and the chip's MD5 of its flash is the same";
  });
  for (const [what, harm] of [["a byte is lost", (bytes, at) => Buffer.concat([bytes.subarray(0, at), bytes.subarray(at + 1)])],
    ["a byte is changed", (bytes, at) => { bytes = Buffer.from(bytes); bytes[at] ^= 1; return bytes; }]]) {
    await say(`${what}, ${way}`, async (port, make) => {
      const reader = make({ way }), size = 0x140000; // it begins in what is by chance
      await reader.connect();
      let done = false;
      const from = port.arrived + 0x60000;
      port.harm = bytes => {
        // One of the data: 0xc0 and 0xdb to 0xdd frame a packet, also when a bit is turned.
        const at = done || port.arrived < from ? -1 : bytes.findIndex(byte => byte < 0xc0);
        done ||= at >= 0;
        return at < 0 ? bytes : harm(bytes, at);
      };
      same(await reader.read(size), size);
      assert.ok(done, "nothing was harmed");
      assert.equal(reader.failures.length, 1, reader.failures.join(" | "));
      return `found and read again (${reader.failures[0]})`;
    });
  }
  await say(`the cable is gone, ${way}`, async (port, make) => {
    const reader = make({ way });
    await reader.connect();
    const from = port.arrived + 0x60000;
    port.harm = bytes => { if (port.arrived > from) port.socket.destroy(); return bytes; };
    await assert.rejects(reader.read(SIZE));
    return "it ends with an error, and gives no bytes";
  });
}
rmSync(folder, { recursive: true });
process.exit(failed ? 1 : 0);
