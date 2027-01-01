// The built page in a browser with an emulated chip on its port, and the commands of the command line on the same chip.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import net from "node:net";
import { fileURLToPath } from "node:url";
import { serve } from "../../web/serve.mjs";
import { steps } from "../../web/test/opened.mjs";
import { standIn, wired } from "../../web/test/port.mjs";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));

/**
 * What the page says once it looked at the reader, with the chip's own answers. `then` gets the page with the steps of web/test/opened.mjs.
 * `build` is the folder of the page in web/. `sending(bytes)` sees each packet for the chip, and gives what of it goes out. Once it gives
 * nothing, the cable is out.
 */
export async function page(browser, number, then, { build = "build", sending = (bytes) => bytes } = {}) {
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
    /** Puts the cable in again. */
    const plug = () => (wire.gone = false);
    /** The page, and with `anew()` once more in the same browser, which has what the first one kept. */
    const anew = async () => {
      const opened = await browser.open(`http://127.0.0.1:${server.address().port}/`, standIn({ "": [] })), tab = { ...opened, ...steps(opened), anew, plug };
      assert.ok(await tab.until("document.documentElement.dataset.ready"));
      return tab;
    };
    const tab = await anew(), said = await tab.end(90000);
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
