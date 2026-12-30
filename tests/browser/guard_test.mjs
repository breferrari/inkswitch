// What the page may send to a reader: `node --test tests/browser/guard_test.mjs`, after `npm ci --ignore-scripts` in that folder. No emulator.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";
import * as library from "esptool-js";
import { guard } from "../../web/reader/guard.js";

const READS = [0x05, 0x06, 0x07, 0x08, 0x0a, 0x0d, 0x13, 0x14, 0xd2];

function guarded() {
  const sent = [];
  const transport = { getInfo: () => "", flushInput() {}, write: async bytes => sent.push(bytes), read: async () => { throw new Error("no answer"); } };
  const loader = guard(new library.ESPLoader({ transport, baudrate: 115200, terminal: { clean() {}, writeLine() {}, write() {} } }));
  return { loader, sent };
}

test("each command that is not on the list is refused before it is sent", () => {
  for (let code = 0; code < 256; code++) {
    const { loader, sent } = guarded();
    if (READS.includes(code)) { loader.command(code, new Uint8Array(16), 0, false); assert.equal(sent.length, 1); continue; }
    assert.throws(() => loader.command(code, new Uint8Array(16), 0, false), /refused/, `0x${code.toString(16)}`);
    assert.equal(sent.length, 0);
  }
});

test("a register is written only if it belongs to a watchdog", async () => {
  // The flash's own controller, a fuse, and the word that keeps the chip in download mode.
  for (const address of [0x60002000, 0x60002058, 0x60007000, 0x6000812c, 0]) {
    const { loader, sent } = guarded();
    await assert.rejects(async () => loader.writeReg(address, 1), /refused/);
    assert.equal(sent.length, 0);
  }
  const { loader, sent } = guarded();
  await assert.rejects(async () => loader.writeReg(0x60008098, 0, 0xffffffff, 0, 1)); // a second write hangs on to it
  const two = new Uint8Array(32); new DataView(two.buffer).setUint32(0, 0x60008098, true); new DataView(two.buffer).setUint32(16, 0x60002000, true);
  assert.throws(() => loader.command(0x09, two), /refused/);
  assert.equal(sent.length, 0);
});

test("the library's own ways to write or erase are refused", async () => {
  const image = "\xe9" + "\0".repeat(4095);
  const ways = {
    eraseFlash: l => l.eraseFlash(), flashBegin: l => l.flashBegin(4096, 0), flashDeflBegin: l => l.flashDeflBegin(4096, 100, 0),
    flashBlock: l => l.flashBlock(new Uint8Array(16), 0, 1), flashDeflBlock: l => l.flashDeflBlock(new Uint8Array(16), 0, 1),
    flashFinish: l => l.flashFinish(), flashDeflFinish: l => l.flashDeflFinish(),
    // Through the registers of the flash's controller: an erase of the whole chip, and the harmless question for its id too.
    chipErase: l => l.runSpiflashCommand(0xc7, new Uint8Array(0), 0), readFlashId: l => l.readFlashId(),
    writeFlash: l => l.writeFlash({ fileArray: [{ data: image, address: 0 }], flashSize: "keep", flashMode: "keep", flashFreq: "keep", eraseAll: false, compress: true }),
  };
  for (const [name, way] of Object.entries(ways)) {
    const { loader, sent } = guarded();
    loader.chip = new library.ROM(); Object.assign(loader.chip, { CHIP_NAME: "ESP32-S3", SPI_REG_BASE: 0x60002000, SPI_USR_OFFS: 0x18, SPI_USR1_OFFS: 0x1c, SPI_USR2_OFFS: 0x20, SPI_W0_OFFS: 0x58, SPI_MOSI_DLEN_OFFS: 0x24, SPI_MISO_DLEN_OFFS: 0x28 });
    loader.readReg = async () => 0;
    await assert.rejects(async () => way(loader), name === "writeFlash" ? Error : /refused/, name);
    assert.equal(sent.length, 0, name);
  }
});

// The registers of the flash's controller, as esptool uses them for `flash-id`.
const USER = 0x60002018, USER2 = 0x60002020;
const ASKED = [[0x60002028, 23], [USER, 0x90000000], [USER2, 0x7000009f], [0x60002058, 0], [0x60002000, 0x40000]];

/** A chip that answers register commands. `cut` ends the connection at that write. */
function answering({ cut = Infinity, busy = 0, refused } = {}) {
  const written = [], sent = [], registers = new Map([[USER, 0x80000000], [USER2, 0x70000000]]);
  const word = (data, at) => new DataView(data.buffer, data.byteOffset).getUint32(at, true);
  // Under the guard: it took the library's own way to send when it was made.
  const inner = new library.ESPLoader({ transport: { getInfo: () => "" }, baudrate: 115200, terminal: { clean() {}, writeLine() {}, write() {} } });
  inner.command = async (code, data) => {
    sent.push(`${code === 0x0a ? "R" : "W"} ${Buffer.from(data).toString("hex")}`);
    if (code === 0x0a) {
      const at = word(data, 0);
      if (at === refused) return [0, Uint8Array.of(1, 5)];
      if (at === 0x60002000) return [busy-- > 0 ? 0x40000 : 0, new Uint8Array(2)];
      return [at === 0x60002058 ? 0x1840c8 : registers.get(at), new Uint8Array(2)];
    }
    if (written.length === cut) throw new Error("the cable is out");
    written.push([word(data, 0), word(data, 4)]); registers.set(word(data, 0), word(data, 4));
    return [0, new Uint8Array(2)];
  };
  return { loader: guard(inner), written, sent, registers };
}

test("the flash's id is asked with these writes alone, and what they changed is put back", async () => {
  const { loader, written, registers } = answering({ busy: 2 });
  assert.equal(await loader.flashId(), 0x1840c8);
  assert.deepEqual(written, [...ASKED, [USER, 0x80000000], [USER2, 0x70000000]]);
  assert.equal(registers.get(USER), 0x80000000);
  assert.equal(registers.get(USER2), 0x70000000);
  for (const [register, value] of ASKED) await assert.rejects(async () => loader.writeReg(register, value), /refused/);
});

test("wherever the question for the id is cut, the registers are closed after it", async () => {
  for (let cut = 0; cut < ASKED.length + 2; cut++) {
    const { loader, written } = answering({ cut });
    await assert.rejects(loader.flashId(), /cable/);
    assert.equal(written.length, cut);
    for (const [register, value] of ASKED) await assert.rejects(async () => loader.writeReg(register, value), /refused/);
  }
  const { loader, registers } = answering({ busy: 100 });
  await assert.rejects(loader.flashId(), /no id/);
  assert.deepEqual([registers.get(USER), registers.get(USER2)], [0x80000000, 0x70000000]);
  await assert.rejects(async () => loader.writeReg(...ASKED[4]), /refused/);
});

test("while the id is asked, another value, another order and another command are refused", async () => {
  const other = [[USER2, 0x700000c7], [0x60002000, 1 << 22], [0x60002000, 0x40000]]; // erase the chip, erase it by the controller's own bit, ask too early
  for (const [register, value] of other) {
    const { loader, written } = answering(), write = loader.writeReg.bind(loader);
    let count = 0;
    loader.writeReg = (...one) => (++count === 3 ? write(register, value) : write(...one));
    await assert.rejects(loader.flashId(), /refused/);
    assert.deepEqual(written, [...ASKED.slice(0, 2), [USER, 0x80000000], [USER2, 0x70000000]]);
  }
  const { loader, written } = answering(), write = loader.writeReg.bind(loader);
  let count = 0;
  loader.writeReg = async (...one) => { if (++count === 3) await loader.command(0x08, new Uint8Array(36)); return write(...one); };
  await assert.rejects(loader.flashId(), /refused/);
  assert.equal(written.filter(([register]) => register === 0x60002000).length, 0);
});

test("the question for the id is esptool's, byte for byte", async () => {
  const recorded = readFileSync(new URL("flash_id.txt", import.meta.url), "utf8").split("\n").filter((line) => /^[RW] /.test(line));
  assert.equal(recorded.length, 11);
  const { loader, sent, registers } = answering();
  registers.set(USER, 0x800000c0); // as it was in the recording
  await loader.flashId();
  assert.deepEqual(sent, recorded);
});

test("a word that the chip refuses is an error, and not the 0 that the library gives", async () => {
  const { loader } = answering({ refused: 0x60007034 });
  assert.equal((await loader.readReg(0x60007034)), 0);
  await assert.rejects(loader.word(0x60007034), /with status/);
  await assert.rejects(answering({ refused: 0x60002058 }).loader.flashId(), /with status/);
});
