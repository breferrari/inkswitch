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

test("a reader that fits is looked at, and nothing about it leaves the page", async () => {
  const chip = made(), page = await opened(chip, { releases: { "": [] } });
  assert.match(await page.end(), /This is on your reader/);
  assert.deepEqual(await page.run("window.did.filters"), [{ usbVendorId: 0x303a }]);
  assert.ok(!restarted(chip), "it stays connected while its owner chooses");
  harmless(chip);
  assert.equal(chip.commands.find(({ op }) => op !== 0x08).op, 0x14, "the locks come first");
  await page.leave();
  assert.ok(restarted(chip));
  assert.equal(await page.run("window.did.opened"), await page.run("window.did.closed"));
  // GitHub is asked for its lists, and hears nothing of the reader.
  const asked = await page.run("window.did.asked");
  assert.ok(asked.length >= 2);
  for (const { href, body, credentials } of asked) {
    assert.match(href, /^https:\/\/api\.github\.com\/repos\/[\w.-]+\/[\w.-]+\/releases\?per_page=100$/);
    assert.deepEqual([body, credentials], [null, "omit"]);
  }
});

test("a reader that is late gets a second try, and the page says so", async () => {
  // The library waits three seconds. Its first word is lost, or comes when the second try has begun.
  for (const late of [null, 3500]) {
    const chip = made(), send = chip.send;
    let times = 0;
    Object.defineProperty(chip, "send", { get: () => (bytes) => {
      if (!bytes.includes("OHAI") || times++) return chip.wire(bytes);
      if (late) setTimeout(() => chip.wire(bytes), late);
    }, set: (wire) => (chip.wire = wire) });
    chip.wire = send;
    const page = await opened(chip, { releases: { "": [] }, more: "new MutationObserver(() => { const said = document.querySelector('#step .soft')?.textContent; if (/slow/.test(said)) window.slow = said; }).observe(document, { childList: true, subtree: true, characterData: true });" });
    assert.match(await page.end(), /This is on your reader/);
    assert.equal(await page.run("window.slow"), "Your reader is slow to answer. Trying again.");
    harmless(chip);
  }
  const quick = await opened(made(), { releases: { "": [] } });
  assert.match(await quick.end(), /This is on your reader/);
});

const broken = () => made().flash.fill(0, 0x8000, 0x9000);

test("another reader, a lock, a damaged table, a later inkswitch and a silent flash stop it", async () => {
  const cases = [
    [/doesn't look like an? .*Its chip or its layout is another one/, { flash: another() }],
    [/This reader is locked.*Its maker or seller closed it/, { flags: 1 }],
    [/This reader is locked/, { registers: { ...FUSES, 0x6000703c: 0x110 } }],
    // Secure download mode: it answers no more than the greeting and the question for its locks.
    [/This reader is locked/, { flags: 4, refuses: (op) => ![0x08, 0x14].includes(op) }],
    [/can't read your reader.*Try another cable/, { refuses: (op, data) => op === 0x0a && data.readUInt32LE(0) === 0x60007034 }],
    [/needs a repair.*Restore a backup of it/, { flash: broken() }],
    [/has a newer inkswitch.*Load the page again/, { flash: later() }],
    [/doesn't look like/, { chip: 5 }],
    [/doesn't look like/, { id: 0x174020 }],
    [/can't read your reader/, { refuses: (op) => op === 0xd2 }],
  ];
  await Promise.all(
    cases.map(async ([says, more]) => {
      const chip = made(more), page = await opened(chip, { releases: { "": [] } });
      const said = await page.end();
      assert.match(said, says);
      assert.deepEqual(await page.run("window.did.asked"), [], "nobody else is asked");
      harmless(chip);
      // Only what happened is said: an unknown chip, and one that refuses all, take no restart.
      assert.equal(restarted(chip), !more.chip && more.flags !== 4);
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
  assert.match(await page.end(), /doesn't look like.*made for another model\. Check the name on the box/);
  harmless(chip);
  // The same bytes under the name for this model, or another file with that length, stop nothing.
  for (const releases of [list(digest, digest), list(none, none)]) assert.match(await (await opened(made(), { releases })).end(), /This is on your reader/);
});

test("a firmware with the mark of another model stops it, wherever the mark lies, and also without GitHub", async () => {
  const says = /doesn't look like.*made for another model/;
  // The page reads in pieces of 0x40000 bytes. The second mark lies over the end of the first piece.
  for (const [length, at] of [[0x12340, 0x120], [0x48000, 0x40000 - 5]]) {
    const chip = made({ flash: asSold(image(MARKS.other, length, at)) }), page = await opened(chip);
    assert.match(await page.end(), says);
    assert.ok(restarted(chip));
    await page.leave("Back");
    harmless(chip);
  }
  // Behind the end of the firmware lies what was there before it.
  const flash = asSold(), end = flash.indexOf(FIRMWARE) + FIRMWARE.length;
  flash.write(MARKS.other, end, "latin1");
  for (const more of [{ flash }, { flash: asSold(image(MARKS.own, 0x12340)) }]) assert.match(await (await opened(made(more))).end(), /This is on your reader/);
});

test("a browser that loses bytes of long packets reads the reader all the same", async () => {
  const chip = made({ harm: (bytes) => (bytes.length > 1024 ? bytes.subarray(257) : bytes) }), page = await opened(chip);
  assert.match(await page.end(), /This is on your reader/);
});

test("a reader whose packets all break is told to restart", async () => {
  const chip = made({ harm: (bytes) => Buffer.concat([bytes.subarray(0, 9), bytes.subarray(10)]) }), page = await opened(chip);
  assert.match(await page.end(), /can't read your reader/);
  assert.ok(restarted(chip));
});

test("a cable that comes out, a reader that falls silent and a closed list end well", async () => {
  const chip = made();
  chip.silent = (op) => (chip.gone = op === 0xd2);
  const page = await opened(chip);
  const said = await page.end();
  assert.match(said, /can't read your reader.*Nothing was written to it/);
  harmless(chip);
  await page.press("(b) => b.textContent === 'Try again'");
  assert.match(await page.run(text), /^Connect your reader/);

  const closed = await opened(made(), { more: "window.nothingChosen = true;" });
  await closed.connect();
  assert.ok(await closed.until("window.did.filters"));
  assert.match(await closed.run(text), /Not in the list\? Press Power/);
});
