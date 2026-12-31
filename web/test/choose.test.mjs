// The screen with what is on the reader and what it gets, from the built page. The reader is a made chip, and so are the firmwares.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { FIRMWARE, MARKS, described, holding, packed } from "./made.mjs";
import { FOLDER, box, give, giveOwn, harmless, made, opener, pickFor, rename, restarted, text, toBackup } from "./opened.mjs";

const pages = opener();
before(pages.begin);
after(pages.end);

/** The firmwares of the data for the model that works, in its order. None is named here. */
const data = readFileSync(new URL("../../profiles/releases.toml", import.meta.url), "utf8").split("[[firmware]]").slice(1).map((entry) => {
  const value = (key) => new RegExp(`^${key} = "(.+)"`, "m").exec(entry)?.[1];
  return { name: value("name"), list: value("list"), file: / = "(.+?)" \}/.exec(entry)[1], stale: { name: value("app_name"), version: /app_name/.test(entry) ? /version = "(.+)"\napp_sha256.+\napp_name/.exec(entry)[1] : null } };
});
/** One card for each firmware: a build of the night is a version of its release. */
const cardsOf = data.filter(({ name }) => !data.some((of) => name.startsWith(`${of.name} `))), nightly = data.find((one) => !cardsOf.includes(one)), night = data.find(({ name }) => nightly.name.startsWith(`${name} `));
const listed = data.filter(({ list }) => list), free = data.filter(({ list }) => !list), stale = data.find(({ stale: { name } }) => name).stale;
const digest = (bytes) => `sha256:${createHash("sha256").update(bytes).digest("hex")}`;
const file = ({ file }, version) => file.replace("*", version);

const NEW = [described("new one", "9.1"), described("new two", "9.1", 0xb000)], OLD = described("old", "8"), OTHER = described("other", "9.1"), MINE = described("mine", "0.1");
/** What GitHub says: each project with a release, an older one, and a file for another model. */
const releases = Object.fromEntries(listed.map((one, i) => [one.list, [
  { tag_name: "9.2rc", assets: [{ name: file(one, "9.2rc"), size: 1, digest: digest(Buffer.from("rc")) }] },
  { tag_name: "v9.1", assets: [{ name: file(one, "9.1"), size: 5400000, digest: digest(NEW[i]) }, ...(i ? [] : [{ name: "other.bin", size: 9, digest: digest(OTHER) }])] },
  { tag_name: "8", assets: i ? [] : [{ name: file(one, "8"), size: 9, digest: digest(OLD) }] },
]]));

const ONE = described("one", "1.0"), TWO = described("two", "2.0", 0xb000);
const click = (page, words) => page.press(`(b) => b.textContent.startsWith(${JSON.stringify(words)})`);
const says = async (page, words) => assert.ok(await page.until(`${words}.test(${text})`, 10000), `${words}: ${await page.run(text)}`);
const go = "document.querySelector('#step .actions .go')?.textContent ?? null", title = "document.querySelector('#step h1').textContent";
/** The menu as the drawn reader has it: name and version of each row. */
const menu = "[...document.querySelectorAll('.screen .row')].map((row) => [row.querySelector('input').value, row.querySelector('span').firstChild.textContent])";
const caption = "document.querySelector('.caption').textContent";
const cards = "[...document.querySelectorAll('.fw')].map((card) => [...card.children].map((part) => part.textContent))";

async function atBoard(flash, { answers = releases, states, more = FOLDER } = {}) {
  const chip = made({ flash: holding(flash, states ?? [[1, 2]]) }), page = await pages.opened(chip, { releases: answers, more });
  await page.end();
  return { page, chip };
}

test("the reader's two boxes, and a second firmware from its card to its file", async () => {
  const { page, chip } = await atBoard([ONE, null]), [first] = listed;
  assert.equal(await page.run(title), "This is on your reader");
  assert.match(await page.run(text), /Add a second firmware\./);
  assert.deepEqual([await box(page, 0), await box(page, 1)], [["one", "1.0"], ["Empty", "Room for a second firmware", "Add a firmware"]], "the only one is not replaced");
  assert.deepEqual([await page.run(menu), await page.run(caption), await page.run(go)], [[["one", "1.0"]], "Click a name to change it", null]);

  await click(page, "Add a firmware");
  assert.deepEqual((await page.run(cards)).map(([name]) => name), [...cardsOf.map(({ name }) => name), "A file of your own"]);
  assert.ok((await page.run(cards)).every(([, about]) => about.length > 5), "each says what it is");
  assert.equal(await page.run("document.querySelectorAll('#step img').length"), 0, "names and no logos");
  await page.press(`(b) => b.className === 'fw' && b.children[0].textContent === ${JSON.stringify(first.name)}`);
  assert.equal(await page.run("document.activeElement.id"), "open-1", "the keyboard stays with the box");
  assert.equal(await page.run(title), "This is what your reader gets");
  assert.deepEqual(await page.run(menu), [["one", "1.0"], [first.name, "9.1"]]);
  assert.deepEqual((await box(page, 1)).slice(0, 2), [first.name, "9.1 Another version"]);
  assert.deepEqual(await page.run("[...document.querySelectorAll('.drop a')].map((a) => [a.textContent, a.href, a.target, a.rel])"), [[`Download ${first.name} from github.com`, `https://github.com/${first.list}/releases/download/v9.1/${file(first, "9.1")}`, "_blank", "noopener noreferrer"]]);
  assert.equal(await page.run(go), null, "its file is missing");

  await give(page, [["renamed.bin", NEW[0]]], "drop");
  assert.ok(await page.until(`${go} === ${JSON.stringify(`Add ${first.name}`)}`));
  assert.match(await page.run(text), /Your books stay\..*Keep the cable in until it's done/);
  assert.doesNotMatch(await page.run(text), /removed|original/, "nothing goes, and its checksum is known");
  harmless(chip);
  assert.deepEqual([...new Set((await page.run("window.did.asked")).map(({ href }) => new URL(href).host))], ["api.github.com"], "no firmware is fetched");
});

test("both are replaced in one go, and to keep one leaves the other as it was chosen", async () => {
  const { page } = await atBoard([ONE, TWO]), [first, second] = listed;
  assert.match(await page.run(text), /Replace one, or both\./);
  await pickFor(page, 0, first.name);
  await give(page, [["a.bin", NEW[0]]]);
  assert.ok(await page.until(`${go} === ${JSON.stringify(`Replace one with ${first.name}`)}`));
  await says(page, /one is removed\. It stays in your backup\./);
  await pickFor(page, 1, second.name);
  await give(page, [["b.bin", NEW[1]]]);
  assert.ok(await page.until(`${go} === 'Replace both'`));
  await says(page, /one and two are removed\. They stay in your backup\./);
  await page.quiet("Keep one");
  assert.equal(await page.run(go), `Replace two with ${second.name}`);
  assert.deepEqual(await page.run(menu), [["one", "1.0"], [second.name, "9.1"]]);
});

test("another version, and two versions of one firmware", async () => {
  const { page } = await atBoard([ONE, TWO]);
  await pickFor(page, 0, night.name);
  await page.quiet("Another version");
  assert.deepEqual(await page.run("[...document.querySelectorAll('.versions button')].map((b) => [b.textContent, b.getAttribute('aria-pressed')])"), [["Current9.1", "true"], ["Previous8", "false"], ["Nightly", "false"]], "and none from before a release");
  await click(page, "Previous");
  assert.deepEqual((await box(page, 0)).slice(0, 2), [night.name, "8 Another version"]);
  await pickFor(page, 1, night.name);
  assert.deepEqual(await page.run(menu), [[`${night.name} 8`, "8"], [`${night.name} 9.1`, "9.1"]], "the menu tells them apart");
  await page.quiet("Another version");
  await click(page, "Nightly");
  await says(page, /Needs its file.*Not tried with inkswitch yet\./);
});

test("a version that nobody tried says so, and one that worked says nothing", async () => {
  const seen = /^version = "(.+)"/m.exec(readFileSync(new URL("../../profiles/releases.toml", import.meta.url), "utf8").split(`name = "${night.name}"`)[1])[1];
  const answers = { ...releases, [night.list]: [{ tag_name: seen, assets: [{ name: file(night, seen), size: 9, digest: digest(OLD) }] }] };
  for (const [all, isUntried] of [[answers, false], [releases, true]]) {
    const { page } = await atBoard([ONE, null], { answers: all });
    await pickFor(page, 1, night.name);
    assert.equal(/Not tried with inkswitch yet\./.test(await page.run(text)), isUntried);
  }
});

test("a file that does not go says why, and another one can be given", async () => {
  const { page, chip } = await atBoard([ONE, null]), bad = described(stale.name, stale.version);
  await pickFor(page, 1, "A file of your own");
  const cases = [
    [NEW[0].subarray(0, 0x5000), /That file is damaged\./],
    [OTHER, /That file was made for another model\./],
    [described("other", "1", 0x9000, MARKS.other), /That file was made for another model\./],
    [bad, /That version doesn't work with inkswitch\./],
    [Buffer.from("a text"), /That file is not a firmware\./],
    [described("long", "1", 0x7a4000), /That file is too big for this reader\./],
  ];
  for (const [bytes, words] of cases) {
    await give(page, [["a.bin", bytes]]);
    await says(page, words);
    assert.equal(await page.run(go), null);
  }
  await give(page, [["mine.bin", MINE]]);
  await says(page, /My firmwareYour fileCan't check if this is the original\./);
  assert.equal(await page.run(go), "Add my firmware");
  assert.doesNotMatch(await page.run(text), /That file|That version/);
  harmless(chip);
});

test("a file that is another one than the chosen can be used anyway", async () => {
  const { page } = await atBoard([ONE, null]), [first] = listed, plain = free.find(({ name }) => !listed.some((one) => name.startsWith(one.name)));
  await pickFor(page, 1, first.name);
  for (const bytes of [MINE, OLD, NEW[1]]) {
    await give(page, [["a.bin", bytes]]);
    await says(page, new RegExp(`That file is not ${first.name} 9\\.1\\. Use it anyway`));
  }
  await page.quiet("Use it anyway");
  assert.deepEqual(await box(page, 1), ["My firmware", "Your file", "Change it", "Leave it empty"], "its checksum is known");
  assert.equal(await page.run(go), "Add my firmware");
  await pickFor(page, 1, plain.name);
  await give(page, [["a.bin", described(first.name, "9.1")]]);
  await says(page, new RegExp(`That file is not ${plain.name}\\. Use it anyway`));
  await give(page, [["full.bin", packed(MINE)]]);
  await says(page, /Can't check if this is the original\./);
  assert.equal(await page.run(go), `Add ${plain.name}`);
});

test("without the lists a file of one's own still goes, and they can be asked for again", async () => {
  const { page } = await atBoard([ONE, null], { answers: {} });
  await click(page, "Add a firmware");
  await says(page, /Couldn't get the list of versions\. A file of your own still works\. Try again/);
  assert.deepEqual((await page.run(cards)).map(([name]) => name), ["A file of your own"]);
  await page.run(`(window.fetch = async (address) => new Response(JSON.stringify(Object.entries(${JSON.stringify(releases)}).find(([name]) => address.includes(name))[1])), 0)`);
  await page.quiet("Try again");
  assert.ok(await page.until(`document.querySelectorAll('.fw').length === ${cardsOf.length + 1}`));
  assert.doesNotMatch(await page.run(text), /Couldn't get/);
});

test("one that cannot stay beside the menu needs others", async () => {
  const bad = described(stale.name, stale.version), { page } = await atBoard([bad, null]);
  assert.match(await page.run(text), /Pick two firmwares\. The .+ one doesn't work beside the boot menu\./);
  assert.match((await box(page, 0))[1], new RegExp(`^${stale.version}, doesn't work beside the boot menu$`));
  assert.deepEqual(await page.run(menu), []);
  await giveOwn(page, 0, MINE);
  assert.equal(await page.run(go), null, "one alone is not enough");
  await giveOwn(page, 1, NEW[0]);
  assert.match(await page.run(go), /^Replace .+ and add my firmware$/);
  const { page: beside } = await atBoard([ONE, bad]);
  assert.deepEqual([(await box(beside, 0)).length, (await box(beside, 1)).at(-1)], [2, "Replace"]);
});

test("a damaged one, an empty slot after a cut, and nothing that starts", async () => {
  const cut = Buffer.from(TWO).fill(0xff, 0x5000), long = described("long", "1", 0x90000), [damaged, none] = [await atBoard([ONE, cut]), await atBoard([cut, null])];
  assert.deepEqual(await box(damaged.page, 1), ["Damaged firmware", "It may not start", "Replace"]);
  assert.match(await none.page.run(text), /Nothing on it can start\. Give it a firmware\..*Room for a firmware/);
  const flash = holding([ONE, long]);
  flash.fill(0xff, flash.indexOf(long), flash.indexOf(long) + 0x10000);
  const page = await pages.opened(made({ flash }), { releases });
  await page.end();
  assert.deepEqual(await box(page, 1), ["Empty", "Was a set-up cut off? Then restore your backup first.", "Add a firmware"]);
});

test("a firmware that says no name and one of the owner's own are told apart", async () => {
  const { page } = await atBoard([FIRMWARE, null]);
  assert.deepEqual([await box(page, 0), (await page.run(menu))[0][0]], [["My firmware", ""], "My firmware"]);
  await giveOwn(page, 1, MINE);
  assert.deepEqual((await page.run(menu)).map(([name]) => name), ["My firmware (first)", "My firmware (second)"]);
  assert.equal(await page.run(go), "Add my firmware");
});

test("a name is typed over in the drawn menu, and what does not go is said there", async () => {
  const { page } = await atBoard([ONE, TWO]);
  await rename(page, 0, "Daily");
  assert.deepEqual([await page.run(go), await page.run(caption)], ["Change the names", "Click a name to change it"]);
  assert.equal(await page.run("document.activeElement.value"), "Daily", "the keyboard stays in the field");
  await rename(page, 0, "Leitür");
  assert.deepEqual([await page.run(go), await page.run(caption)], [null, "The menu can't show ü"]);
  await rename(page, 0, "");
  await page.run(`document.execCommand("insertText", false, "${"n".repeat(40)}")`); // as from a keyboard: a value set by a script has no limit
  assert.deepEqual([await page.run(go), await page.run(caption)], ["Change the names", "Click a name to change it"], "the field takes no name that is too long");
  assert.equal((await page.run(menu))[0][0], "n".repeat(32));
  await rename(page, 0, "two");
  assert.deepEqual([await page.run(go), await page.run(caption)], [null, "Give them two different names"]);
  assert.equal(await page.run(title), "This is on your reader", "nothing is promised for names that do not go");
  await rename(page, 0, "");
  await page.run("(document.activeElement.dispatchEvent(new Event('change')), 0)");
  assert.deepEqual([await page.run(menu), await page.run(go)], [[["one", "1.0"], ["two", "2.0"]], null]);
});

test("Cancel and the logo let go of the reader and lead to the first screen", async () => {
  for (const by of ["Cancel", "logo"]) {
    const { page, chip } = await atBoard([ONE, null]);
    if (by === "Cancel") await page.leave();
    else {
      assert.equal(await page.run("(document.getElementById('home').click(), document.getElementById('home').ariaDisabled)"), "false");
      assert.ok(await page.until(`/^Two firmwares/.test(${text})`));
    }
    assert.ok(restarted(chip));
    assert.equal(await page.run("window.did.opened"), await page.run("window.did.closed"));
    harmless(chip);
  }
});

test("this build saves the backup, and says that it can't change a reader", async () => {
  const { page, chip } = await atBoard([ONE, null]);
  await giveOwn(page, 1, MINE);
  await toBackup(page);
  await says(page, /This page can't change a reader yet\. The command line can\./);
  assert.ok(restarted(chip));
  harmless(chip, { backup: true });
});
