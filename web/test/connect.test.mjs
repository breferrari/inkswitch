// The built page with a made chip on its port: what it asks for, what it finds, and that nothing goes on from a wrong reader.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { serve } from "../serve.mjs";
import { openBrowser } from "./browser.mjs";
import { Chip } from "./chip.mjs";
import { FIRMWARE, FUSES, another, asSold, later } from "./made.mjs";
import { standIn, wired } from "./port.mjs";

const folder = process.env.PAGE ?? fileURLToPath(new URL("../build", import.meta.url));
const servers = [];
let browser;
before(async () => (browser = await openBrowser()));
after(async () => {
  await browser?.close();
  for (const server of servers) server.closeAllConnections(), server.close();
});

const text = "document.getElementById('step').textContent";
const buttons = "[...document.querySelectorAll('#step button')]";

async function opened(chip, { releases = {}, more = "" } = {}) {
  const server = await serve(folder, 0, undefined, wired(chip));
  servers.push(server);
  const page = await browser.open(`http://127.0.0.1:${server.address().port}/`, standIn(releases) + more);
  assert.ok(await page.until("document.documentElement.dataset.ready"));
  const press = async (which) => assert.ok(await page.run(`(() => { const b = ${buttons}.find(${which}); b?.click(); return Boolean(b) && !b.disabled; })()`), which);
  const pick = async () => {
    await press("(b) => !b.disabled"); // the brand
    await press("(b) => !b.disabled && b.closest('[aria-labelledby=models]')");
    await press("(b) => b.textContent === 'Go on'");
  };
  const connect = async () => {
    await pick();
    await press("(b) => b.classList.contains('alt')"); // the first answer is the picked model
    await press("(b) => b.textContent === 'Connect the reader'");
  };
  /** Connects, and gives what the page says at the end. */
  const end = async () => {
    await connect();
    assert.ok(await page.until(`${buttons}.some((b) => b.textContent === 'Start again')`, 30000), await page.run(text));
    return page.run(text);
  };
  return { ...page, press, pick, connect, end };
}

const made = (more = {}) => new Chip({ flash: asSold(), registers: FUSES, ...more });

/** Nothing that writes the flash went out, no register but those named, and no question for the owner's settings or the reader's address. */
function harmless(chip) {
  const word = (data, at) => data.readUInt32LE(at);
  for (const { op, data } of chip.commands) {
    assert.ok([0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0d, 0x14, 0xd2].includes(op), `command ${op.toString(16)}`);
    if (op === 0x09) assert.ok([0x60008098, 0x6000809c, 0x600080b0, 0x600080b4, 0x600080b8, 0x60002000, 0x60002018, 0x60002020, 0x60002028, 0x60002058].includes(word(data, 0)), word(data, 0).toString(16));
    if (op === 0x0a) assert.ok(![0x60007044, 0x60007048].includes(word(data, 0)), "the reader's address");
    if (op === 0xd2) assert.ok(word(data, 0) + word(data, 4) <= 0x9000 || word(data, 0) >= 0xe000, "the owner's settings");
  }
}

test("a model that is not supported can be seen and not picked", async () => {
  const page = await opened(made());
  const models = readFileSync(new URL("../../profiles/models.toml", import.meta.url), "utf8");
  const brands = [...new Set([...models.matchAll(/^brand = "(.+)"/gm)].map((found) => found[1]))];
  const shown = await page.run(`${buttons}.filter((b) => b.closest('.tiles')).map((b) => [b.firstChild.textContent, b.disabled])`);
  assert.ok(shown.length > 5 && shown.every(([name]) => brands.includes(name)));
  assert.deepEqual(shown.map(([, disabled]) => disabled), shown.map((_, i) => i > 0));
  await page.run(`${buttons}.forEach((b) => b.disabled && b.click())`);
  await page.press("(b) => !b.disabled");
  const picked = await page.run(`${buttons}.filter((b) => b.closest('[aria-labelledby=models]')).map((b) => b.disabled)`);
  assert.ok(picked.length > 1 && picked.indexOf(false) === 0 && picked.lastIndexOf(false) === 0);
  await page.run(`${buttons}.forEach((b) => b.disabled && b.click())`);
  assert.equal(await page.run(`${buttons}.find((b) => b.classList.contains('go')).disabled`), true);
  assert.equal(await page.run("window.did.filters"), null);
});

test("any other answer than the picked model leads no further, and says why", async () => {
  const page = await opened(made());
  await page.pick();
  const answers = await page.run(`${buttons}.filter((b) => b.closest('[aria-labelledby=question]')).map((b) => b.textContent)`);
  assert.ok(answers.length >= 3);
  const go = `${buttons}.find((b) => b.textContent === 'Connect the reader')`;
  assert.equal(await page.run(`${go}.disabled`), true);
  for (const answer of answers.slice(1)) {
    await page.press(`(b) => b.textContent === ${JSON.stringify(answer)}`);
    assert.match(await page.run("document.querySelector('#step [role=status]').textContent"), /Nothing was written to your reader/);
    await page.run(`${go}.click()`);
    assert.equal(await page.run(`${go}.disabled`), true, answer);
  }
  assert.equal(await page.run("window.did.filters"), null);
  await page.press(`(b) => b.textContent === ${JSON.stringify(answers[0])}`);
  assert.equal(await page.run(`${go}.disabled`), false);
});

test("a reader that fits is found, and told to restart", async () => {
  const chip = made();
  const page = await opened(chip, { releases: { "": [] } });
  const said = await page.end();
  assert.match(said, /This fits.*inkswitch isn't on it yet.*Nothing was written/);
  assert.doesNotMatch(said, /GitHub/);
  assert.deepEqual(await page.run("window.did.filters"), [{ usbVendorId: 0x303a }]);
  assert.equal(await page.run("window.did.opened"), await page.run("window.did.closed"));
  harmless(chip);
  assert.equal(chip.commands.find(({ op }) => op !== 0x08).op, 0x14, "the locks come first");
  assert.ok(chip.commands.some(({ op, data }) => op === 0x09 && data.readUInt32LE(0) === 0x60008098 && data.readUInt32LE(4) >>> 31 === 1), "the restart");
  // GitHub is asked for its lists, and hears nothing of the reader.
  const asked = await page.run("window.did.asked");
  assert.ok(asked.length >= 2);
  for (const { href, body, credentials } of asked) {
    assert.match(href, /^https:\/\/api\.github\.com\/repos\/[\w.-]+\/[\w.-]+\/releases\?per_page=100$/);
    assert.deepEqual([body, credentials], [null, "omit"]);
  }
});

test("another reader, a lock, a later inkswitch and a silent flash stop it", async () => {
  const cases = [
    [/doesn't look like.*no profile has this partition table/i, { flash: another() }],
    [/This reader is locked.*secure boot is on/i, { flags: 1 }],
    [/This reader is locked.*download mode over USB is off/i, { registers: { ...FUSES, 0x6000703c: 0x110 } }],
    // Secure download mode: it answers no more than the greeting and the question for its locks.
    [/This reader is locked/, { flags: 4, refuses: (op) => ![0x08, 0x14].includes(op) }],
    [/can't tell whether this reader is locked.*cannot be read/i, { refuses: (op, data) => op === 0x0a && data.readUInt32LE(0) === 0x60007034 }],
    [/Another version of inkswitch.*later version.*/i, { flash: later() }],
    [/doesn't look like.*its chip is an ESP32-C3/i, { chip: 5 }],
    [/doesn't look like.*flash of this size/i, { id: 0x174020 }],
    [/can't tell what is on it/i, { refuses: (op) => op === 0xd2 }],
  ];
  await Promise.all(
    cases.map(async ([says, more]) => {
      const chip = made(more), page = await opened(chip, { releases: { "": [] } });
      const said = await page.end();
      assert.match(said, says);
      assert.match(said, /Nothing was written to your reader/);
      assert.deepEqual(await page.run("window.did.asked"), [], "nobody else is asked");
      harmless(chip);
      // Only what happened is said: an unknown chip, and one that refuses all, take no restart.
      assert.equal(/told it to restart/.test(said), !more.chip && more.flags !== 4);
      if (more.chip) assert.ok(chip.commands.every(({ op }) => op !== 0x09), "a register of an unknown chip");
    }),
  );
});

test("a firmware that was released for another model stops it", async () => {
  const digest = `sha256:${createHash("sha256").update(FIRMWARE).digest("hex")}`;
  const data = readFileSync(new URL("../../profiles/releases.toml", import.meta.url), "utf8");
  const [, repository, pattern] = /^list = "(.+)"[^]*?^files = \{ ".+" = "(.+)" \}/m.exec(data);
  const list = (ours, other) => ({ [repository]: [{ tag_name: "9", assets: [{ name: pattern.replace("*", "9"), size: 1000, digest: ours }, { name: "other-9.bin", size: FIRMWARE.length, digest: other }] }], "": [] });
  const none = `sha256:${"0".repeat(64)}`;
  const chip = made(), page = await opened(chip, { releases: list(none, digest) });
  assert.match(await page.end(), /made for another model.*other-9\.bin/);
  harmless(chip);
  // The same bytes under the name for this model, or another file with that length, stop nothing.
  for (const releases of [list(digest, digest), list(none, none)]) assert.match(await (await opened(made(), { releases })).end(), /This fits/);
});

test("without GitHub it says that this was not checked", async () => {
  assert.match(await (await opened(made())).end(), /This fits.*GitHub gave no list.*didn't check/);
});

test("a cable that comes out, a reader that falls silent and a closed list end well", async () => {
  const chip = made();
  chip.silent = (op) => (chip.gone = op === 0xd2);
  const page = await opened(chip);
  const said = await page.end();
  assert.match(said, /The connection ended.*Nothing was written/);
  assert.doesNotMatch(said, /told it to restart/);
  harmless(chip);
  await page.press("(b) => b.textContent === 'Start again'");
  assert.match(await page.run(text), /Who makes your reader/);

  const closed = await opened(made(), { more: "window.nothingChosen = true;" });
  await closed.connect();
  assert.ok(await closed.until("window.did.filters"));
  assert.match(await closed.run(text), /Connect the reader/);
});
