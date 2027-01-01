// Flashes of made readers. No byte of them is from a real one. The tables come from the first profile, so no model is named here.
import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";

const PROFILES = new URL("../../profiles/", import.meta.url);
const folder = new URL(`${readdirSync(PROFILES, { withFileTypes: true }).find((entry) => entry.isDirectory()).name}/`, PROFILES);
const TYPES = { app: 0, data: 1 }, SUBTYPES = { factory: 0, ota: 0, ota_0: 0x10, ota_1: 0x11, nvs: 2, coredump: 3, spiffs: 0x82, littlefs: 0x83 };
const number = (text) => Number(text);

/** Entries of [type, subtype, offset, size, name] as ESP-IDF writes them, with their MD5. */
export function table(entries) {
  const all = Buffer.alloc(0xc00, 0xff);
  entries.forEach(([type, subtype, offset, size, name], i) => {
    const entry = all.subarray(i * 32, (i + 1) * 32).fill(0);
    entry.set([0xaa, 0x50, type, subtype]);
    entry.writeUInt32LE(offset, 4);
    entry.writeUInt32LE(size, 8);
    entry.write(name, 12, "latin1");
  });
  const at = entries.length * 32;
  all.set([0xeb, 0xeb], at);
  all.set(createHash("md5").update(all.subarray(0, at)).digest(), at + 16);
  return all;
}

const shipped = [...readFileSync(new URL("reader.toml", folder), "utf8").split("[table_as_shipped]")[1].matchAll(/^(\w+) *= \{ offset = (\w+), *size = (\w+)/gm)].map(([, name, offset, size]) => {
  const kind = { nvs: [1, 2], otadata: [1, 0], app0: [0, 0x10], app1: [0, 0x11], coredump: [1, 3] }[name] ?? [1, 0x82];
  return [...kind, number(offset), number(size), name];
});
const installed = readFileSync(new URL("partitions.csv", folder), "utf8").split("\n").filter((line) => line.trim() && !line.startsWith("#")).map((line) => {
  const [name, type, subtype, offset, size] = line.split(",").map((part) => part.trim());
  return [number(TYPES[type] ?? type), number(SUBTYPES[subtype] ?? subtype), number(offset), number(size), name];
});

/** An image with one part, as long as asked for. Its text makes it one of a kind. `settings` is what it says of the flash: 16 MB, at 80 MHz. */
export function image(text, length = 0x400, at = 0x120, settings = 0x4f) {
  const parts = Buffer.alloc(length - 24 - 8 - 48), body = Buffer.concat([Buffer.alloc(32), parts, Buffer.alloc(16)]);
  body.set([0xe9, 1, 2, settings]);
  body[12] = 9;
  body[23] = 1;
  body.writeUInt32LE(0x3c000020, 24);
  body.writeUInt32LE(parts.length, 28);
  body.write(text, at, "latin1");
  body[body.length - 1] = body.subarray(32, 32 + parts.length).reduce((sum, byte) => sum ^ byte, 0xef);
  return Buffer.concat([body, createHash("sha256").update(body).digest()]);
}

function flash(entries, loader, firmware) {
  const all = Buffer.alloc(0x1000000, 0xff);
  all.set(image(loader, 0x400, 0x120, 0x40), 0); // at 40 MHz, as the loader of the model has it
  all.set(table(entries), 0x8000);
  all.set(firmware, entries.find(([type, subtype]) => type === 0 && subtype === 0x10)[2]);
  return all;
}

/** The marks of `profiles/models.toml`: those of the model that the tests pick, and the first of another one. */
export const MARKS = (() => {
  const models = readFileSync(new URL("models.toml", PROFILES), "utf8").split("[[model]]").slice(1);
  const of = (model) => [...(/^marks = \[([^]*?)^\]/m.exec(model)?.[1] ?? "").matchAll(/text = "(.+?)"/g)].map(([, text]) => text);
  const name = (model) => ["brand", "name"].map((key) => new RegExp(`^${key} = "(.+)"`, "m").exec(model)[1]).join(" ");
  const [own] = models.filter((model) => /^profile = /m.test(model)), [other] = models.filter((model) => model !== own && of(model).length);
  return { own: of(own)[0], model: name(own), other: of(other)[0], otherModel: name(other) };
})();

export const FIRMWARE = image("a firmware", 0x12340);
export const asSold = (firmware = FIRMWARE) => flash(shipped, "a loader", firmware);

/** With an app description, which says a name, a version and that of ESP-IDF, and with a mark if it is given. */
export function described(name, version, length = 0x9000, mark = "", idf = "v5.5.1") {
  const body = image(mark, length).subarray(0, -32), text = Buffer.alloc(0x100);
  text.writeUInt32LE(0xabcd5432, 0);
  text.write(version, 0x10, "latin1");
  text.write(name, 0x30, "latin1");
  text.write(idf, 0x70, "latin1");
  body.set(text, 0x20);
  body[body.length - 1] = body.subarray(32, body.length - 16).reduce((sum, byte) => sum ^ byte, 0xef);
  return Buffer.concat([body, createHash("sha256").update(body).digest()]);
}

/** Two slots with these firmwares, or none, and otadata with a sequence and a state for each of its two halves. `ours`: with inkswitch, as a "whole" one or a "part", which has no menu app. */
export function holding([first, second], states = [], ours = null) {
  const entries = ours ? installed : shipped, all = flash(entries, ours ? "inkswitch loader: made" : "a loader", Buffer.alloc(0));
  const at = (type, subtype) => entries.find((entry) => entry[0] === type && entry[1] === subtype)[2];
  if (first) all.set(first, at(0, 0x10));
  if (second) all.set(second, at(0, 0x11));
  if (ours === "whole") all.set(described("inkswitch_menu", "1"), at(0, 0));
  states.forEach(([sequence, state], i) => {
    const half = all.subarray(at(1, 0) + i * 0x1000);
    half.writeUInt32LE(sequence, 0);
    half.writeUInt32LE(state, 24);
    half.writeUInt32LE(crc32(half.subarray(0, 4), 0), 28);
  });
  return all;
}

/** With the record of a later version of inkswitch. */
export function later() {
  const all = flash(installed, "inkswitch loader: made", FIRMWARE), record = readFileSync(new URL("../../common/testdata/record-v1.bin", import.meta.url));
  record[4] = 2;
  record.writeUInt32LE(crc32(record.subarray(0, 248)), 248);
  all.set(record, installed.find(([, , , , name]) => name === "iswrec")[2]);
  return all;
}

/** otadata has its checksum begun at 0, and the record at the usual start. */
function crc32(bytes, start = ~0) {
  let crc = start;
  for (const byte of bytes) {
    crc ^= byte;
    for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
  }
  return ~crc >>> 0;
}

/** Another reader that an owner may take for the first one. installer/cli/tests/page.rs has the same table, and says where it is from. */
export function another() {
  const all = asSold();
  all.set(table([[1, 2, 0x9000, 0xc000, "nvs"], [1, 0, 0x15000, 0x2000, "otadata"], [0, 0, 0x20000, 0xc0000, "safeboot"], [0, 0x10, 0xe0000, 0xe70000, "app"], [1, 0x82, 0xf50000, 0x80000, "spiffs"], [1, 3, 0xfd0000, 0x10000, "coredump"]]), 0x8000);
  return all;
}

/** The fuses of the reader in docs/proofs/p1-read-restore.md. What is not here reads as 0. */
export const FUSES = { 0x60007034: 0xd1f5, 0x6000703c: 0x100, 0x60007050: 2 << 18, 0x6000706c: 1 };

/** A maker's full package: a loader, a table and one firmware, as the flash has them. It ends with the firmware. */
export function packed(firmware) {
  const all = holding([firmware, null]);
  return all.subarray(0, 0x10000 + firmware.length);
}
