// The page: asks for the port, shows how the read went, and compares. What it says of the flash are sums and times alone.
import * as library from "./node_modules/esptool-js/bundle.js";
import { md5 } from "./node_modules/esptool-js/lib/md5.js";
import { Reader, hex } from "./reader/reader.js";

const SIZE = 0x1000000, ESPRESSIF = 0x303a;
const $ = id => document.getElementById(id);
const say = text => { $("now").textContent = text; };
const STILL = "If the reader stays as it is, take the cable off and press Power.";
let flash = null;

function row(name, value) {
  const line = $("result").tBodies[0].insertRow(), head = document.createElement("th");
  head.scope = "row"; head.textContent = name;
  line.append(head); line.insertCell().textContent = value;
  $("result").hidden = false;
}

function differences(one, other) {
  if (one.length !== other.length) return `The file has ${other.length} bytes, and the flash ${one.length}.`;
  const sectors = [];
  for (let at = 0; at < one.length; at += 4096) if (one.subarray(at, at + 4096).some((byte, i) => byte !== other[at + i])) sectors.push(at);
  return sectors.length ? `${sectors.length} of ${one.length / 4096} sectors differ. The first is at 0x${sectors[0].toString(16)}, the last at 0x${sectors.at(-1).toString(16)}.` : "Every byte is the same.";
}

async function run(port) {
  const way = document.querySelector("input[name=way]:checked").value, began = performance.now();
  const reader = new Reader({ ...library, md5 }, port, { way });
  const seconds = from => `${((performance.now() - from) / 1000).toFixed(1)} s`;
  let connected = false, restarted = false, ended = "Done.";
  row("Way", way === "small" ? "packets of 256 bytes" : "the library's");
  try {
    say("Restarting the reader into download mode.");
    await reader.connect();
    connected = true;
    const from = performance.now();
    $("progress").hidden = false;
    const read = await reader.read(SIZE, (done, all) => { $("progress").value = done / all; say(`Reading: ${(done / 0x100000).toFixed(1)} of ${all / 0x100000} MB, ${seconds(from)}. Leave the cable in.`); });
    row("Bytes", `${read.length}, to 0x${read.length.toString(16)}`);
    row("Time of the read", seconds(from));
    say("Asking the reader for the MD5 of its whole flash.");
    const told = await reader.md5(SIZE), found = hex(md5(read));
    row("MD5 of what arrived", found);
    row("MD5 that the reader gives", told);
    row("Result", told === found ? "The same" : "NOT the same");
    if (told === found) { flash = read; $("after").hidden = false; }
  } catch (error) {
    ended = "It ended before the whole flash was read.";
    row("Result", `${error.message.replace(/\.+$/, "")}. There is nothing to save.`);
  }
  row("Pieces read again", reader.failures.length ? reader.failures.join("; ") : "none");
  if (connected) restarted = await reader.restart().then(() => true, () => false);
  // The restart takes the port away, so an error here is the expected end.
  await reader.close().catch(() => {});
  row("In all", seconds(began));
  say(`${ended} ${restarted ? "The reader was told to restart. " : connected ? "The reader could not be told to restart. " : ""}${STILL}`);
}

$("start").onclick = async () => {
  let port;
  try { port = await navigator.serial.requestPort({ filters: [{ usbVendorId: ESPRESSIF }] }); } catch { return say("No reader was chosen."); }
  $("start").disabled = true;
  $("result").tBodies[0].replaceChildren(); $("after").hidden = true; $("compared").textContent = ""; flash = null;
  try { await run(port); } finally { $("start").disabled = false; $("progress").hidden = true; }
};

$("other").onchange = async event => {
  const file = event.target.files[0];
  if (file) $("compared").textContent = differences(flash, new Uint8Array(await file.arrayBuffer()));
};

$("save").onclick = () => {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([flash])); link.download = "flash.bin"; link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 60000);
};

if (!navigator.serial) { $("start").disabled = true; say("This browser cannot open a serial port. Chrome, Edge, and Firefox from version 151 on can."); }
