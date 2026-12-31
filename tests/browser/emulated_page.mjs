// The built page in a browser with an emulated chip on its port, and the commands of the command line on the same chip.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import net from "node:net";
import { fileURLToPath } from "node:url";
import { serve } from "../../web/serve.mjs";
import { standIn, wired } from "../../web/test/port.mjs";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
export const text = "document.getElementById('step').textContent", buttons = "[...document.querySelectorAll('#step button')]";

/**
 * What the page says at the end, with the chip's own answers. `build` is the folder of the page in web/, and `model` the name of the reader to
 * pick, or the first. `sending(bytes)` sees each packet for the chip, and gives what of it goes out. Once it gives nothing, the cable is out.
 */
export async function page(browser, number, then, { build = "build", model, sending = (bytes) => bytes } = {}) {
  const socket = net.connect(number, "127.0.0.1").setNoDelay(true);
  await new Promise((done, wrong) => socket.once("connect", done).once("error", wrong));
  const wire = {
    send() {},
    receive(bytes) {
      const part = sending(bytes);
      if (part?.length) socket.write(part);
      this.gone = part !== bytes;
    },
  };
  socket.on("data", (bytes) => wire.gone || wire.send(bytes)).on("error", () => {});
  const server = await serve(here(`../../web/${build}`), 0, undefined, wired(wire));
  try {
    const tab = await browser.open(`http://127.0.0.1:${server.address().port}/`, standIn({ "": [] }));
    assert.ok(await tab.until("document.documentElement.dataset.ready"));
    const isModel = `b.closest('[aria-labelledby=models]')${model ? ` && b.textContent.startsWith(${JSON.stringify(model)})` : ""}`;
    for (const which of ["b.closest('.tiles')", isModel, "b.textContent === 'Continue'", "b.textContent === 'Connect'"]) await tab.run(`${buttons}.find((b) => ${which}).click()`);
    assert.ok(await tab.until(`${buttons}.some((b) => ['Start again', 'Not now'].includes(b.textContent))`, 90000), await tab.run(text));
    const said = await tab.run(text);
    if (then) await then(tab);
    return said;
  } finally {
    server.closeAllConnections();
    server.close();
    socket.destroy();
  }
}

/** One command of the command line on that chip, with `typed` as the owner's answer. */
export const commandLine = (number, args, typed = "") =>
  new Promise((done) => {
    const child = execFile(here("../../installer/target/debug/examples/emulated_chip"), [String(number), ...args], { maxBuffer: 1 << 26 }, (error, out, err) => done({ code: error?.code ?? 0, said: out + err }));
    child.stdin.end(typed);
  });
