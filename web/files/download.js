// Hands a file to the owner as a download, and tells the files of a backup apart. The page cannot see where a download went.
import { isPacked, unpacked } from "./archive.js";

/** `parts` are the bytes. The browser holds them for a minute, and has begun to take them by then. */
export function download(name, parts) {
  const address = URL.createObjectURL(new Blob(parts, { type: "application/octet-stream" }));
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(address), 60000);
}

const SMALL = 0x10000; // no flash is as short, and no description as long

/** The flash with its name and its description, from one archive or from two files, whatever a browser called them. Gives null for what is not there. */
export async function given(files) {
  let all = await Promise.all([...files].map(async (file) => ({ name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) })));
  if (all.length === 1 && isPacked(all[0].bytes)) all = unpacked(all[0].bytes);
  const texts = all.filter(({ bytes }) => bytes.length < SMALL), flashes = all.filter(({ bytes }) => bytes.length >= SMALL);
  if (texts.length > 1 || flashes.length > 1) return { flash: null, description: null };
  return { name: flashes[0]?.name, flash: flashes[0]?.bytes ?? null, description: texts.length ? new TextDecoder().decode(texts[0].bytes) : null };
}
