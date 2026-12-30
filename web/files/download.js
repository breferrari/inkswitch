// Hands a file to the owner as a download, and takes files back. The page cannot see where a download went.

/** Needs a click of its own for each file: some browsers ask before a second one. */
export function download(name, bytes) {
  const address = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  link.click();
  // The browser has begun to take it by then. Kept longer, the page would hold the bytes twice.
  setTimeout(() => URL.revokeObjectURL(address), 60000);
}

/** Tells a flash and a description apart, whatever a browser called them. Gives null for what is not there. */
export async function given(files) {
  const all = [...files], text = all.find((file) => file.size < 0x10000), flash = all.find((file) => file !== text);
  return { flash: flash ? new Uint8Array(await flash.arrayBuffer()) : null, description: text ? await text.text() : null };
}
