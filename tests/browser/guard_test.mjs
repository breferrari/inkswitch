// What the page may send to a reader: `node --test tests/browser/guard_test.mjs`, after `npm ci --ignore-scripts` in that folder. No emulator.
import assert from "node:assert/strict";
import test from "node:test";
import * as library from "esptool-js";
import { guard } from "./reader.js";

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
