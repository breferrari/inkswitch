// Drives a browser for the tests of the page: the one that BROWSER names, a Chromium or a Firefox, or one that the computer has. Each speaks a protocol of its own.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

const KNOWN = ["/usr/bin/google-chrome", "/usr/bin/chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"];

/** `open(url, before)` opens a page, and runs the code `before` ahead of the page's own. `close()` ends the browser. */
export async function openBrowser() {
  const program = process.env.BROWSER ?? KNOWN.find((path) => existsSync(path));
  if (!program) throw new Error("No browser was found. Name one in BROWSER.");
  const profile = mkdtempSync(join(tmpdir(), "inkswitch-page-"));
  const firefox = /firefox/i.test(basename(program));
  const flags = firefox ? ["--profile", profile] : [`--user-data-dir=${profile}`, "--no-first-run", "about:blank"];
  const child = spawn(program, ["--headless", "--remote-debugging-port=0", ...flags], { stdio: ["ignore", "ignore", "pipe"] });
  const address = await new Promise((found, failed) => {
    let said = "";
    child.stderr.on("data", (more) => {
      const line = /(?:DevTools|WebDriver BiDi) listening on (ws:\S+)/.exec((said += more));
      if (line) found(line[1]);
    });
    child.once("error", failed);
    child.once("exit", () => failed(new Error(`The browser ended: ${said}`)));
  });
  const send = await connect(firefox ? `${address}/session` : address);
  if (firefox) await send("session.new", { capabilities: {} });
  return {
    async open(url, before) {
      const { run, heard } = await (firefox ? openInFirefox : openInChromium)(send, url, before);
      /** Waits until the expression is true. Gives false if that takes too long. */
      const until = async (expression, ms = 5000) => {
        for (const end = Date.now() + ms; Date.now() < end; await new Promise((later) => setTimeout(later, 50))) if (await run(`Boolean(${expression})`).catch(() => false)) return true;
        return false;
      };
      return { run, until, heard };
    },
    async close() {
      const ended = new Promise((end) => child.once("exit", end));
      // Asked to end, it first ends the processes that it started. Killed, it leaves them writing to the profile for a moment.
      send(firefox ? "browser.close" : "Browser.close").catch(() => {});
      const late = setTimeout(() => child.kill("SIGKILL"), 5000);
      await ended;
      clearTimeout(late);
      await rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}

/** Both protocols number their questions, and answer with the number. */
async function connect(address) {
  const socket = new WebSocket(address);
  await new Promise((open, failed) => {
    socket.addEventListener("open", open, { once: true });
    socket.addEventListener("error", () => failed(new Error(`No answer at ${address}`)), { once: true });
  });
  const waiting = new Map();
  let last = 0;
  socket.addEventListener("message", ({ data }) => {
    const { id, result, error, message } = JSON.parse(data);
    const { done, failed } = waiting.get(id) ?? {};
    waiting.delete(id);
    if (error) failed?.(new Error(message ?? error.message));
    else done?.(result);
  });
  return (method, params = {}, more = {}) =>
    new Promise((done, failed) => {
      waiting.set(++last, { done, failed });
      socket.send(JSON.stringify({ id: last, method, params, ...more }));
    });
}

// The Chrome DevTools Protocol
async function openInChromium(send, url, before) {
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  await send("Page.enable", {}, { sessionId });
  if (before) await send("Page.addScriptToEvaluateOnNewDocument", { source: before }, { sessionId });
  await send("Page.navigate", { url }, { sessionId });
  /** What a screen reader gets of the page, in its order: a role and a text for each. */
  const heard = async () => {
    const { nodes } = await send("Accessibility.getFullAXTree", {}, { sessionId });
    const all = new Map(nodes.map((node) => [node.nodeId, node])); // they come level by level
    const from = (id) => [id, ...(all.get(id)?.childIds ?? []).flatMap(from)];
    return from(nodes[0].nodeId).map((id) => all.get(id)).filter((node) => node && !node.ignored).map((node) => [node.role.value, node.name?.value ?? ""]);
  };
  const run = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, { sessionId });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  return { run, heard };
}

// WebDriver BiDi
async function openInFirefox(send, url, before) {
  const { context } = await send("browsingContext.create", { type: "tab" });
  if (before) await send("script.addPreloadScript", { functionDeclaration: `() => { ${before} }`, contexts: [context] });
  await send("browsingContext.navigate", { context, url, wait: "none" });
  const run = async (expression) => {
    // The protocol gives lists and objects in a form of its own, so they come as text.
    const asked = `(async () => JSON.stringify(await (${expression})))()`;
    const { result, exceptionDetails } = await send("script.evaluate", { expression: asked, target: { context }, awaitPromise: true, resultOwnership: "none" });
    if (exceptionDetails) throw new Error(exceptionDetails.text);
    return result.value === undefined ? undefined : JSON.parse(result.value);
  };
  return { run, heard: null }; // The protocol does not give it.
}
