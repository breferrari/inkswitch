// Drives a browser for the tests of the page: the browser in BROWSER, or one that the computer has. Chromium speaks this protocol, Firefox does not.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const KNOWN = ["/usr/bin/google-chrome", "/usr/bin/chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"];

export async function openBrowser(...flags) {
  const program = process.env.BROWSER ?? KNOWN.find((path) => existsSync(path));
  if (!program) throw new Error("No browser was found. Name a Chromium in BROWSER.");
  const profile = mkdtempSync(join(tmpdir(), "inkswitch-page-"));
  const child = spawn(program, ["--headless", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", ...flags, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const address = await new Promise((found, failed) => {
    let said = "";
    child.stderr.on("data", (more) => {
      const line = /DevTools listening on (ws:\S+)/.exec((said += more));
      if (line) found(line[1]);
    });
    child.once("error", failed);
    child.once("exit", () => failed(new Error(`The browser ended: ${said}`)));
  });
  const socket = new WebSocket(address);
  await new Promise((open) => socket.addEventListener("open", open, { once: true }));
  const waiting = new Map();
  let last = 0;
  socket.addEventListener("message", ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    const { done, failed } = waiting.get(id) ?? {};
    waiting.delete(id);
    if (error) failed?.(new Error(error.message));
    else done?.(result);
  });
  const send = (method, params = {}, sessionId) =>
    new Promise((done, failed) => {
      waiting.set(++last, { done, failed });
      socket.send(JSON.stringify({ id: last, method, params, sessionId }));
    });

  return {
    /** Opens a page. `run` gives the value of an expression there. */
    async open(url) {
      const { targetId } = await send("Target.createTarget", { url });
      const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
      const run = async (expression) => {
        const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, sessionId);
        if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
        return result.value;
      };
      /** Waits until the expression is true, or gives false after some seconds. */
      const until = async (expression, ms = 5000) => {
        for (const end = Date.now() + ms; Date.now() < end; await new Promise((later) => setTimeout(later, 50))) if (await run(`Boolean(${expression})`).catch(() => false)) return true;
        return false;
      };
      return { run, until, send: (method, params) => send(method, params, sessionId) };
    },
    async close() {
      const ended = new Promise((end) => child.once("exit", end));
      child.kill();
      await ended;
      rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    },
  };
}
