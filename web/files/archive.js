// The one form in which a backup leaves the page: an archive that holds the flash and its description as they are, without compression,
// so that any tool can take them out. Only this file knows the form.
const LOCAL = 0x04034b50, CENTRAL = 0x02014b50, END = 0x06054b50;
const LOCAL_BYTES = 30, CENTRAL_BYTES = 46, END_BYTES = 22;
const UTF8 = 0x800, FIRST_DAY = 0x21; // names in UTF-8, and 1980-01-01, because no time is told

const CRC = Uint32Array.from({ length: 256 }, (_, n) => {
  for (let bit = 0; bit < 8; bit++) n = n & 1 ? (n >>> 1) ^ 0xedb88320 : n >>> 1;
  return n;
});
function crc(bytes) {
  let sum = 0xffffffff;
  for (const byte of bytes) sum = CRC[(sum ^ byte) & 0xff] ^ (sum >>> 8);
  return ~sum >>> 0;
}

/** Fields of 2 or 4 bytes, as `[bytes, value]`. */
function fields(all) {
  const view = new DataView(new ArrayBuffer(all.reduce((sum, [bytes]) => sum + bytes, 0)));
  let at = 0;
  for (const [bytes, value] of all) {
    if (bytes === 2) view.setUint16(at, value, true);
    else view.setUint32(at, value, true);
    at += bytes;
  }
  return new Uint8Array(view.buffer);
}

/** `base` is the name without an ending. Gives the name of the archive and its parts, for a Blob. */
export function packed(base, flash, description) {
  const files = [[`${base}.bin`, flash], [`${base}.bin.toml`, new TextEncoder().encode(description)]];
  const parts = [], central = [];
  let at = 0;
  for (const [name, bytes] of files) {
    const called = new TextEncoder().encode(name);
    const shared = [[2, 20], [2, UTF8], [2, 0], [2, 0], [2, FIRST_DAY], [4, crc(bytes)], [4, bytes.length], [4, bytes.length], [2, called.length], [2, 0]];
    parts.push(fields([[4, LOCAL], ...shared]), called, bytes);
    central.push(fields([[4, CENTRAL], [2, 20], ...shared, [2, 0], [2, 0], [2, 0], [4, 0], [4, at]]), called);
    at += LOCAL_BYTES + called.length + bytes.length;
  }
  const size = central.reduce((sum, { length }) => sum + length, 0);
  return { name: `${base}.zip`, parts: [...parts, ...central, fields([[4, END], [2, 0], [2, 0], [2, files.length], [2, files.length], [4, size], [4, at], [2, 0]])] };
}

/** Whether these bytes begin as an archive does. A flash never does: its loader begins with another byte. */
export const isPacked = (bytes) => bytes.length > END_BYTES && new DataView(bytes.buffer, bytes.byteOffset).getUint32(0, true) === LOCAL;

/** The files in an archive by their names, also in one that another tool packed again without compression. Throws if it is none that can be read. */
export function unpacked(bytes) {
  try {
    return read(bytes);
  } catch (error) {
    throw error instanceof RangeError ? new Error("the archive is damaged") : error; // a place in it lies behind its end
  }
}

function read(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), found = [];
  let end = bytes.length - END_BYTES;
  while (end >= 0 && view.getUint32(end, true) !== END) end--;
  if (end < 0) throw new Error("the archive is cut off");
  let at = view.getUint32(end + 16, true);
  for (let left = view.getUint16(end + 10, true); left > 0; left--) {
    if (view.getUint32(at, true) !== CENTRAL) throw new Error("the archive is damaged");
    const [form, size, name, more, said, from] = [view.getUint16(at + 10, true), view.getUint32(at + 24, true), view.getUint16(at + 28, true), view.getUint16(at + 30, true), view.getUint16(at + 32, true), view.getUint32(at + 42, true)];
    if (form !== 0) throw new Error("the archive was packed anew with compression. Unpack it, and give the two files in it");
    const start = from + LOCAL_BYTES + view.getUint16(from + 26, true) + view.getUint16(from + 28, true), content = bytes.subarray(start, start + size);
    if (content.length !== size || crc(content) !== view.getUint32(at + 16, true)) throw new Error("the archive is damaged");
    found.push({ name: new TextDecoder().decode(bytes.subarray(at + CENTRAL_BYTES, at + CENTRAL_BYTES + name)), bytes: content });
    at += CENTRAL_BYTES + name + more + said;
  }
  return found;
}
