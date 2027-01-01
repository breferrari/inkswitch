// The form of the download: that other tools read it, and what the page takes back.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { isPacked, packed, unpacked } from "../files/archive.js";

const FLASH = Buffer.alloc(0x20000, 0xff).fill("a loader", 0, 8), TOLD = 'format = 1\nmodel = "a reader"\n';
const made = () => { const { name, parts } = packed("a-reader-2027-01-31", FLASH, TOLD); return { name, bytes: new Uint8Array(Buffer.concat(parts)) }; };

test("another tool takes both files out, as they went in", () => {
  const folder = mkdtempSync(join(tmpdir(), "archive-")), { name, bytes } = made();
  try {
    assert.equal(name, "a-reader-2027-01-31.zip");
    writeFileSync(join(folder, name), bytes);
    execFileSync("unzip", ["-q", name], { cwd: folder }); // it compares the checksums
    assert.ok(readFileSync(join(folder, "a-reader-2027-01-31.bin")).equals(FLASH));
    assert.equal(readFileSync(join(folder, "a-reader-2027-01-31.bin.toml"), "utf8"), TOLD);
  } finally {
    rmSync(folder, { recursive: true });
  }
});

test("the page takes its own back, and says no to one that is cut off or changed", () => {
  const { bytes } = made();
  assert.ok(isPacked(bytes) && !isPacked(FLASH));
  const [flash, told] = unpacked(bytes);
  assert.ok(FLASH.equals(flash.bytes) && Buffer.from(told.bytes).toString() === TOLD);
  assert.throws(() => unpacked(bytes.subarray(0, bytes.length - 30)), /cut off/);
  const lost = bytes.slice();
  lost.fill(0xff, lost.length - 6, lost.length - 2); // where the list begins
  assert.throws(() => unpacked(lost), /the archive is damaged/);
  const changed = bytes.slice();
  changed[0x1000] ^= 1;
  assert.throws(() => unpacked(changed), /damaged/);
});
