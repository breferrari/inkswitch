// Hands a file to the owner as a download, and takes files back. The page cannot see where a download went.

/** Needs a click of its own for each file: some browsers ask before a second one. Gives what takes the bytes back from the browser: until then, or for a minute, it holds them. */
export function download(name, bytes) {
  const address = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  link.click();
  const release = () => URL.revokeObjectURL(address);
  setTimeout(release, 60000); // The browser has begun to take it by then.
  return release;
}

/** Tells a flash and a description apart, whatever a browser called them. Gives null for what is not there, and for both unless there are two files. */
export async function given(files) {
  const all = files.length === 2 ? [...files] : [], text = all.find((file) => file.size < 0x10000), flash = all.find((file) => file !== text);
  return { flash: flash ? new Uint8Array(await flash.arrayBuffer()) : null, description: text ? await text.text() : null };
}
