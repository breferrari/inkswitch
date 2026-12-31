// The built page with a made chip on its port: what it asks for, what it finds, and that nothing goes on from a wrong reader.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { FIRMWARE, FUSES, MARKS, another, asSold, image, later } from "./made.mjs";
import { buttons, harmless, made, opener, restarted, text } from "./opened.mjs";

const pages = opener();
const { opened } = pages;
before(pages.begin);
after(pages.end);

test("every model can be picked, and only one that works leads on", async () => {
  const page = await opened(made());
  const models = readFileSync(new URL("../../profiles/models.toml", import.meta.url), "utf8").split("[[model]]").slice(1);
  const value = (model, key) => new RegExp(`^${key} = "(.+)"`, "m").exec(model)?.[1];
  const shown = models.filter((model) => !value(model, "never")), tile = (label, name) => page.press(`(b) => b.closest('[aria-labelledby=${label}]') && b.textContent === ${JSON.stringify(name)}`);
  assert.ok(shown.length > 5);
  for (const model of shown) {
    const name = value(model, "name"), works = Boolean(value(model, "profile"));
    await tile("brands", value(model, "brand"));
    await tile("models", name);
    assert.equal(await page.run(`${buttons}.find((b) => b.textContent === 'Continue').disabled`), !works, name);
    const [said, screen] = [await page.run(text), await page.run("document.querySelector('.screen').textContent")];
    if (works) assert.match(said, /your books stay/);
    else {
      assert.ok(said.includes(`Not for the ${name} yet. ${value(model, "why_not")}`), said);
      assert.ok(screen.includes(`${name}To be continued`), screen);
    }
    assert.equal(await page.run("document.querySelectorAll('.case .key').length"), [...model.matchAll(/\{ role = /g)].length, name);
  }
  assert.equal(await page.run("window.did.filters"), null);
});

test("the step before the browser's list names the port, the model that looks alike, and the key that wakes the reader", async () => {
  const page = await opened(made());
  await page.pick();
  const said = await page.run(text);
  assert.match(said, /Plug it in, and press Power.*USB JTAG\/serial debug unit/);
  const [, alike] = /mixed_up_with\]\]\nmodel = "(.+)"/.exec(readFileSync(new URL("../../profiles/models.toml", import.meta.url), "utf8"));
  assert.ok(said.includes(`Box says ${alike}? inkswitch doesn't work on that one yet.`), said);
  assert.deepEqual(await page.run("[...document.querySelectorAll('.key.on')].map((key) => key.textContent)"), ["Power"]);
  assert.equal(await page.run("document.querySelectorAll('.cable').length"), 1);
  await page.press("(b) => b.textContent === 'Back'");
  assert.match(await page.run(text), /Which model/);
});

test("a reader that fits is found, and told to restart", async () => {
  const chip = made();
  const page = await opened(chip, { releases: { "": [] } });
  const said = await page.end();
  assert.match(said, /This fits.*inkswitch isn't on it yet.*Nothing was written/);
  assert.match(await page.leave(), /Nothing was written.*told it to restart/);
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

test("a firmware with the mark of another model stops it, wherever the mark lies, and also without GitHub", async () => {
  const says = new RegExp(`made for another model.*first slot says that it was made for the ${MARKS.otherModel}, and you picked the ${MARKS.model}.*${MARKS.other}.*still save a backup`);
  // The page reads in pieces of 0x40000 bytes. The second mark lies over the end of the first piece.
  for (const [length, at] of [[0x12340, 0x120], [0x48000, 0x40000 - 5]]) {
    const chip = made({ flash: asSold(image(MARKS.other, length, at)) }), page = await opened(chip);
    assert.match(await page.end(), says);
    assert.match(await page.leave(), /made for another model.*pick the right reader/);
    harmless(chip);
  }
  // Behind the end of the firmware lies what was there before it.
  const flash = asSold(), end = flash.indexOf(FIRMWARE) + FIRMWARE.length;
  flash.write(MARKS.other, end, "latin1");
  for (const more of [{ flash }, { flash: asSold(image(MARKS.own, 0x12340)) }]) assert.match(await (await opened(made(more))).end(), /This fits/);
});

test("without GitHub it says that this was not checked", async () => {
  assert.match(await (await opened(made())).end(), /This fits.*GitHub gave no list.*didn't check/);
});

test("a browser that loses bytes of long packets reads the reader all the same", async () => {
  const chip = made({ harm: (bytes) => (bytes.length > 1024 ? bytes.subarray(257) : bytes) }), page = await opened(chip);
  assert.doesNotMatch(await page.end(), /The connection ended/);
});

test("a reader whose packets all break is told to restart", async () => {
  const chip = made({ harm: (bytes) => Buffer.concat([bytes.subarray(0, 9), bytes.subarray(10)]) }), page = await opened(chip);
  assert.match(await page.end(), /The connection ended/);
  assert.ok(restarted(chip));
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
  assert.match(await closed.run(text), /Not in the list\? Press Power/);
});
