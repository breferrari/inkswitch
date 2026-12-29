// The page of the write test: writes the parts of wanted.js to the chip that is chosen, and says how it went.
import * as library from "./node_modules/esptool-js/bundle.js";
import { PARTS } from "./wanted.js";
import { Writer } from "./writer.js";

const ESPRESSIF = 0x303a;
const $ = id => document.getElementById(id);
const say = text => { $("now").textContent = text; };

function row(name, value) {
  const line = $("result").tBodies[0].insertRow(), head = document.createElement("th");
  head.scope = "row"; head.textContent = name;
  line.append(head); line.insertCell().textContent = value;
  $("result").hidden = false;
}

async function run(port) {
  const writer = new Writer(library, port, PARTS), began = performance.now();
  let ended = "Every part is as wanted.", connected = false;
  try {
    say("Connecting.");
    await writer.connect();
    connected = true;
    $("progress").hidden = false;
    await writer.write((done, all) => { $("progress").value = done / all; say(`${done / 1024} of ${all / 1024} KB are as wanted.`); });
  } catch (error) {
    ended = `It stopped: ${error.message}.`;
    // Whatever was refused at the mark waits in download mode with its watchdogs off.
    if (!connected) ended += ` Nothing was written. ${await writer.restart().then(() => "It was told to restart.", () => "It could not be told to restart.")} If a reader stays as it is, take the cable off and press Power.`;
  }
  row("Result", ended);
  row("Pieces written", writer.written.length ? writer.written.map(at => `0x${at.toString(16)}`).join(", ") : "none");
  row("Time", `${((performance.now() - began) / 1000).toFixed(1)} s`);
  await writer.close().catch(() => {});
  say(ended);
}

$("start").onclick = async () => {
  let port;
  try { port = await navigator.serial.requestPort({ filters: [{ usbVendorId: ESPRESSIF }] }); } catch { return say("No chip was chosen."); }
  $("start").disabled = true;
  $("result").tBodies[0].replaceChildren();
  try { await run(port); } finally { $("start").disabled = false; $("progress").hidden = true; }
};
if (!navigator.serial) { $("start").disabled = true; say("This browser cannot open a serial port."); }
