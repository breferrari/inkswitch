// The backup from the built page: where it goes, what counts as saved, and what does not. The reader is a made chip.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { after, before, test } from "node:test";
import { MARKS, described, holding, image } from "./made.mjs";
import { buttons, harmless, made, opener, text } from "./opened.mjs";

const pages = opener();
before(pages.begin);
after(pages.end);

const FLASH = holding([described("one", "1.0"), null]);
FLASH.write("a secret network", 0x9000, "latin1");
const SHA = createHash("sha256").update(FLASH).digest("hex");
const ADDRESS = { 0x60007044: 0xab, 0x60007048: 0x0200 }; // made up
const reader = async (more = {}) => {
  const chip = made({ flash: FLASH, ...more });
  for (const [at, value] of Object.entries(ADDRESS)) chip.registers.set(Number(at), value);
  return chip;
};

/** The browser's private file system stands in for the folder that an owner picks. `failing` changes what a handle does. The page itself must never use it. */
const folder = (failing = "") => `
  window.made = async () => (await navigator.storage.getDirectory()).getDirectoryHandle("backups", { create: true });
  window.picks = [];
  window.showDirectoryPicker = async (asked) => {
    window.picks.push(asked);
    const real = await window.made();
    ${failing}
    return real;
  };
  window.inside = async () => {
    const all = {};
    for await (const [name, handle] of (await window.made()).entries()) {
      const bytes = await (await handle.getFile()).arrayBuffer();
      const sum = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((b) => b.toString(16).padStart(2, "0")).join("");
      all[name] = { size: bytes.byteLength, sum, text: bytes.byteLength < 5000 ? new TextDecoder().decode(bytes) : null };
    }
    return all;
  };`;

/** A browser without folders. What it downloads is kept, by name. */
const NO_FOLDER = `
  window.showDirectoryPicker = undefined;
  window.taken = {};
  const blobs = new Map(), address = URL.createObjectURL.bind(URL);
  URL.createObjectURL = (blob) => { const at = address(blob); blobs.set(at, blob); return at; };
  HTMLAnchorElement.prototype.click = function () { window.taken[this.download] = blobs.get(this.href); };
  window.giveBack = (files) => {
    const all = new DataTransfer(), input = [...document.querySelectorAll("#step input[type=file]")].at(-1);
    for (const file of files) all.items.add(file);
    input.files = all.files;
    input.dispatchEvent(new Event("change"));
  };`;

const click = (page, words) => page.press(`(b) => b.textContent === '${words}'`);
const title = (page, words, ms = 40000) => page.until(`document.querySelector('#step h1')?.textContent === ${JSON.stringify(words)}`, ms);
const has = async (page, words) => assert.ok(await title(page, words), await page.run(text));

async function atBackup(chip, more) {
  const page = await pages.opened(chip, { releases: { "": [] }, more });
  await page.end();
  await click(page, "Save a backup");
  return page;
}

test("both files go into the picked folder, whole, and nothing leaves the page meanwhile", async () => {
  const chip = await reader(), page = await atBackup(chip, folder());
  const before = await page.run(text);
  assert.match(before, /two files, and a restore needs both.*Wi-Fi networks and their passwords.*no way to send it.*online service/);
  const asked = await page.run("window.did.asked.length");
  await page.run("performance.clearResourceTimings()");
  const sent = chip.commands.length;
  await click(page, "Choose a folder");
  await has(page, "Your backup is saved");
  assert.deepEqual(await page.run("window.picks"), [{ mode: "readwrite" }]);
  assert.equal(await page.run("window.did.asked.length"), asked, "no other place is asked");
  assert.deepEqual(await page.run("performance.getEntriesByType('resource').map((one) => new URL(one.name).pathname).filter((path) => !path.startsWith('/port/'))"), []);
  const inside = await page.run("window.inside()"), [flash, description] = Object.keys(inside).sort();
  assert.match(flash, /^[a-z0-9-]+-\d{4}-\d\d-\d\d\.bin$/);
  assert.equal(description, `${flash}.toml`);
  assert.deepEqual([inside[flash].size, inside[flash].sum], [FLASH.length, SHA]);
  assert.match(inside[description].text, /mac = "02:00:00:00:00:ab"/);
  assert.match(inside[description].text, /compared_with_chip_by_esptool = "esptool-js \d+\.\d+\.\d+"/);
  const end = await page.run(text);
  assert.match(end, /Nothing was written to your reader.*told it to restart/);
  assert.doesNotMatch(before + end, /02:00|00:ab/, "the address is shown");
  assert.ok(chip.commands.slice(sent).some(({ op }) => op === 0x13), "the chip's own checksum");
  harmless(chip, { backup: true });
});

test("a name that is taken stays as it is, also if only the description has it", async () => {
  const page = await atBackup(await reader(), folder());
  await page.run(`(async () => {
    const here = await window.made();
    window.taken = async (name, text) => { const file = await (await here.getFileHandle(name, { create: true })).createWritable(); await file.write(text); await file.close(); };
    const real = here.getFileHandle.bind(here);
    window.showDirectoryPicker = async () => new Proxy(here, { get: (from, key) => key !== "getFileHandle" ? from[key] : async (name, options) => {
      window.first ??= name;
      if (name === window.first && !window.put) { window.put = true; await window.taken(name + ".toml", "older"); }
      return real(name, options);
    } });
  })()`);
  await click(page, "Choose a folder");
  await has(page, "Your backup is saved");
  const inside = await page.run("window.inside()"), first = await page.run("window.first");
  assert.equal(inside[`${first}.toml`].text, "older");
  assert.equal(inside[first], undefined);
  assert.equal(inside[first.replace(".bin", "-2.bin")].sum, SHA);
});

test("each failure of a folder says what to do, and needs no second read", async () => {
  const wrap = (body) => `return new Proxy(real, { get: (from, key) => key === "name" ? "backups" : key !== "getFileHandle" ? from[key] : async (name, options) => {
    const handle = await from.getFileHandle(name, options);
    if (!options) return handle;
    ${body}
  } });`;
  const thrown = (kind) => `throw new DOMException("made up", "${kind}")`;
  const cases = [
    [wrap(`return { createWritable: async () => ({ write: async () => { ${thrown("QuotaExceededError")}; }, close: async () => {} }) };`), /The disk is full/, true],
    [wrap(`return { createWritable: async () => ({ write: async () => {}, close: async () => { ${thrown("InvalidStateError")}; } }) };`), /could not be written/, true],
    [wrap(`return { createWritable: async () => ({ write: async () => {}, close: async () => {} }), getFile: () => handle.getFile() };`), /not what the page wrote/, true],
    [wrap(thrown("NotAllowedError")), /didn't let the page write there/, false],
  ];
  for (const [failing, says, left] of cases) {
    const chip = await reader(), page = await atBackup(chip, folder(failing));
    await click(page, "Choose a folder");
    await has(page, "Not saved yet");
    const words = await page.run(text), read = chip.commands.length;
    assert.match(words, says);
    assert.match(words, /There is no backup yet/);
    assert.equal(/Delete what was left/.test(words), left, words);
    // A window that is closed hides nothing of what the first try left.
    await page.run(`window.showDirectoryPicker = async () => { ${thrown("AbortError")}; }`);
    await click(page, "Choose another folder");
    assert.ok(await page.until(`/No folder was chosen/.test(${text})`), await page.run(text));
    assert.equal(/Delete what was left/.test(await page.run(text)), left);
    await page.run("window.showDirectoryPicker = window.made");
    await click(page, "Choose another folder");
    await has(page, "Your backup is saved");
    assert.equal(chip.commands.length, read, "the reader was asked again");
  }
});

test("a closed or refused window reads nothing, and leaves the download", async () => {
  for (const [kind, says] of [["AbortError", /No folder was chosen. Nothing was read yet/], ["SecurityError", /didn't let the page write there.*Nothing was read yet/]]) {
    const chip = await reader(), page = await atBackup(chip, folder(`throw new DOMException("made up", "${kind}");`)), before = chip.commands.length;
    await click(page, "Choose a folder");
    assert.ok(await page.until("document.querySelector('#step [role=status]')"));
    assert.match(await page.run(text), says);
    assert.equal(chip.commands.length, before);
    assert.ok(await page.run(`${buttons}.some((b) => b.textContent === 'Download instead')`));
  }
});

test("without folders the backup counts only once both downloads came back", async () => {
  const chip = await reader(), page = await atBackup(chip, NO_FOLDER);
  assert.match(await page.run(text), /downloads folder.*online service.*give them back once/);
  assert.doesNotMatch(await page.run(text), /choose one/);
  await click(page, "Read my reader");
  await has(page, "Not saved yet");
  await click(page, "Download the backup");
  await click(page, "Download its description");
  const names = await page.run("Object.keys(window.taken)");
  assert.equal(names.length, 2);
  const back = async (files, says) => {
    await page.run(`(async () => { const [flash, text] = await Promise.all(Object.values(window.taken).map((blob) => blob.arrayBuffer())); window.giveBack(${files}); })()`);
    if (!says) return;
    assert.ok(await page.until(`${says}.test(${text})`, 20000), await page.run(text));
    assert.equal(await page.run("document.querySelector('#step h1').textContent"), "Not saved yet");
  };
  await back('[new File([flash], "a.bin")]', /Give both files at once/);
  await back('[new File([flash], "a.bin"), new File([text], "a.toml"), new File([text], "b.toml")]', /only these two/);
  await back('[new File([flash.slice(1)], "a.bin"), new File([text], "a.toml")]', /not the backup that the page made.*two newest files/);
  await back('[new File([flash], "a.bin"), new File([new TextDecoder().decode(text).replace("esptool-js", "older")], "a.toml")]', /another backup, and a whole one/);
  await back('[new File([text], "renamed (1).toml"), new File([flash], "renamed (1).bin")]');
  await has(page, "Your backup is saved");
  assert.match(await page.run(text), /Rename the small file to renamed \(1\)\.bin\.toml/);
  harmless(chip, { backup: true });
});

test("a stop names what this run left on the computer", async () => {
  const chip = await reader(), page = await atBackup(chip, folder('const get = real.getFileHandle.bind(real); real.getFileHandle = async (name, how) => { const handle = await get(name, how); return how?.create ? { createWritable: async () => { throw new DOMException("made up", "QuotaExceededError"); } } : handle; };'));
  await click(page, "Choose a folder");
  await has(page, "Not saved yet");
  await page.run("(HTMLAnchorElement.prototype.click = function () {}, window.revoked = 0, URL.revokeObjectURL = () => window.revoked++, 0)");
  await click(page, "Download instead");
  assert.ok(await page.until(`${buttons}.some((b) => b.textContent === "Download the backup")`));
  await click(page, "Download the backup");
  await click(page, "Stop without a backup");
  await has(page, "You stopped it");
  assert.match(await page.run(text), /Delete what was left in the folder backups.*[-0-9]+\.bin.*Delete what was left in your downloads folder.*[-0-9]+\.bin/);
  assert.equal(await page.run("window.revoked"), 1, "the browser still holds the bytes for a download");
});

test("bytes that the chip does not have make no file", async () => {
  const chip = await reader(), page = await atBackup(chip, folder());
  chip.flash = Buffer.from(FLASH);
  const answer = chip.send;
  chip.silent = (op) => { if (op === 0x13) chip.flash[0x9000] ^= 1; return false; }; // it changes between the read and the checksum
  chip.send = answer;
  await click(page, "Choose a folder");
  await has(page, "There is no backup");
  assert.match(await page.run(text), /made no file.*another checksum/);
  assert.deepEqual(await page.run("window.inside()"), {});
});

test("Stop and a cable that comes out make no file", async () => {
  const chip = await reader(), page = await atBackup(chip, folder());
  await click(page, "Choose a folder");
  assert.ok(await page.until("document.querySelector('#step progress')?.value > 0", 20000));
  await click(page, "Stop");
  await has(page, "You stopped it");
  assert.deepEqual(await page.run("window.inside()"), {});

  const other = await reader(), cut = await atBackup(other, folder());
  other.silent = (op) => (other.gone = op === 0xd2);
  await click(cut, "Choose a folder");
  await has(cut, "The connection ended");
  assert.deepEqual(await cut.run("window.inside()"), {});
});

test("a lost description is made again only for what the reader still has", async () => {
  for (const same of [true, false]) {
    const chip = await reader(), page = await atBackup(chip, NO_FOLDER);
    // The page gets the file from the owner. Here it is built in the page from the same bytes.
    await page.run(`(async () => { const all = new Uint8Array(${FLASH.length}).fill(255); for (const [at, part] of ${JSON.stringify(parts(FLASH))}) all.set(Uint8Array.from(atob(part), (c) => c.charCodeAt(0)), at); all[0x9000] ^= ${same ? 0 : 1}; window.giveBack([new File([all], "old.bin")]); })()`);
    await has(page, same ? "The description is back" : "There is no backup");
    if (!same) continue;
    await click(page, "Download the description");
    assert.match(await page.run("window.taken['old.bin.toml'].text()"), /mac = "02:00:00:00:00:ab"/);
  }
});

/** The sectors that are not erased. */
function parts(flash) {
  const all = [];
  for (let at = 0; at < flash.length; at += 0x1000) {
    const sector = flash.subarray(at, at + 0x1000);
    if (sector.some((byte) => byte !== 0xff)) all.push([at, sector.toString("base64")]);
  }
  return all;
}

test("a reader whose firmware was made for another model gives its backup, also without GitHub, and no way on to a choice", async () => {
  const chip = await reader({ flash: holding([image(MARKS.other, 0x9000), null]) }), page = await pages.opened(chip, { more: folder() });
  assert.match(await page.end(), /made for another model/);
  await click(page, "Save a backup");
  await has(page, "Save a backup");
  await click(page, "Choose a folder");
  await has(page, "Your backup is saved");
  const said = await page.run(text);
  assert.match(said, /doesn't go on from here/);
  assert.doesNotMatch(said, /Choose the firmwares/);
  harmless(chip, { backup: true });
});
