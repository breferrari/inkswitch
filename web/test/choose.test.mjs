// The choice of the firmwares from the built page, and the files that an owner gives for them. The reader is a made chip, and so are the firmwares.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { after, before, test } from "node:test";
import { MARKS, described, holding, image, packed } from "./made.mjs";
import { FOLDER, buttons, give, harmless, made, opener, text, toChoice } from "./opened.mjs";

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
const title = "document.querySelector('#step h1').textContent", go = "document.querySelector('#step .go')";
const cards = "[...document.querySelectorAll('.fw')].map((card) => [card.children[0].textContent, card.children[1].textContent, card.disabled, card.getAttribute('aria-pressed')])";
const click = (page, words) => page.press(`(b) => b.textContent.startsWith(${JSON.stringify(words)})`);
const card = (page, name) => page.press(`(b) => b.className === 'fw' && b.children[0].textContent === ${JSON.stringify(name)}`);
/** Takes a version, with the keyboard on its button. */
const version = async (page, words) => {
  const kept = await page.run(`(() => { const b = [...document.querySelectorAll('.versions button')].find((b) => !b.disabled && b.textContent.startsWith(${JSON.stringify(words)})); b.focus(); b.click(); return document.activeElement.id === b.id && b.id !== ""; })()`);
  assert.ok(kept, "the keyboard stays there");
};
const versions = "[...document.querySelectorAll('.versions button')].map((b) => [b.textContent, b.disabled, b.getAttribute('aria-pressed')])";
const count = (page, number) => page.press(`(b) => b.className === 'many' && b.children[0].textContent === '${number}'`);
const says = async (page, words) => assert.ok(await page.until(`${words}.test(${text})`, 10000), `${words}: ${await page.run(text)}`);

async function atChoice(flash, { answers = releases, states } = {}) {
  const chip = made({ flash: flash.length === 2 ? holding(flash, states ?? [[1, 2]]) : flash }), page = await pages.opened(chip, { releases: answers, more: FOLDER });
  await page.end();
  await toChoice(page);
  return { page, chip };
}

test("one new firmware beside the one that is there, from the choice to the file", async () => {
  const { page, chip } = await atChoice([ONE, null]), [first] = listed;
  assert.equal(await page.run("document.querySelectorAll('#step [aria-pressed=true]').length"), 0, "nothing is chosen beforehand");
  assert.deepEqual(await page.run(`[${go}.disabled, ${go}.textContent]`), [true, "Choose 1 or 2"]);
  assert.match(await page.run(text), /Add one.*Keep one.*Two new ones.*one goes, but stays in your backup/);
  await count(page, 1);
  assert.equal(await page.run("document.querySelectorAll('.fws [aria-pressed=true]').length"), 0);
  const all = await page.run(cards);
  assert.deepEqual(all.map(([name]) => name), [...cardsOf.map(({ name }) => name), "A file of your own"]);
  assert.equal(all[cardsOf.indexOf(night)][1], "Current, previous and nightly");
  assert.match(all[cardsOf.findIndex((one) => !one.list)][1], /^From \w/, "one version, and no list that says it");
  assert.equal(await page.run("document.querySelectorAll('.versions').length"), 0);
  assert.equal(await page.run("document.querySelectorAll('#step img').length"), 0, "names and no logos");

  await card(page, first.name);
  const shown = await page.run(versions);
  assert.deepEqual(shown.map(([, , pressed]) => pressed), ["true", "false", "false"], "the current one, until the owner takes another");
  assert.match(shown.map(([words]) => words).join("|"), /^Current9\.1, 5\.1 MB\|Previous8, 0\.0 MB\|NightlyFrom \w+/, "and none from before a release");
  await page.press("(b) => b.textContent === 'Go on'");
  assert.equal(await page.run(title), "Get the file");
  assert.deepEqual(await page.run("[...document.querySelectorAll('.get a')].map((a) => [a.href, a.target, a.rel])"), [[`https://github.com/${first.list}/releases/download/v9.1/${file(first, "9.1")}`, "_blank", "noopener noreferrer"]]);
  assert.equal(await page.run(`${go}.disabled`), true);

  await give(page, [["other.bin", OTHER], ["a.txt", Buffer.from("a text")], ["cut.bin", NEW[0].subarray(0, 0x5000)], ["mine.bin", MINE], ["two.bin", NEW[1]]]);
  await says(page, /other\.bin.*It is other\.bin, which was made for another model.*a\.txt.*no firmware image.*cut\.bin.*damaged or cut off/);
  await says(page, /mine\.bin.*GitHub has no file with this checksum/);
  await says(page, /two\.bin.*you didn't choose that one/);
  assert.equal(await page.run(`${go}.disabled`), true);
  await give(page, [["renamed.bin", NEW[0]]], "drop");
  await says(page, /renamed\.binGitHub has the same checksum for it/);
  await page.press("(b) => b.textContent === 'Go on'");
  assert.match(await page.run(text), /First slotoneIt stays.*Second slot.* 9\.1It is new.*can't change a reader yet.*Nothing was written/);
  harmless(chip, { backup: true });
  const asked = await page.run("window.did.asked");
  assert.deepEqual([...new Set(asked.map(({ href }) => new URL(href).host))], ["api.github.com"], "no firmware is fetched");
});

test("two new ones at once, in any order, and one that was not chosen in between", async () => {
  const { page } = await atChoice([ONE, TWO]);
  assert.match(await page.run(text), /Replace one.*Replace both.*one and two go, but stay in your backup/);
  await count(page, 2);
  for (const { name } of listed.slice(0, 2)) await card(page, name);
  assert.ok((await page.run(cards)).every(([, , off, pressed]) => off === (pressed === "false")), "no third one");
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["b.bin", NEW[1]], ["a.bin", NEW[0]]]);
  await says(page, /a\.binGitHub has the same.*b\.binGitHub has the same/);
  await page.press("(b) => b.textContent === 'Go on'");
  assert.match(await page.run(text), new RegExp(`First slot${listed[0].name} 9\\.1It is new.*Second slot${listed[1].name} 9\\.1It is new`));
});

test("without an answer from GitHub it says so, and takes a file as the owner's own", async () => {
  const { page } = await atChoice([ONE, TWO], { answers: {} }), [first] = listed;
  await count(page, 1);
  assert.equal(await page.run(`${go}.textContent`), "Choose which one goes");
  await click(page, "two");
  assert.match(await page.run(text), /GitHub didn't answer/);
  assert.doesNotMatch(await page.run(cards).then(String), /9\.1|previous/);
  await card(page, first.name);
  assert.match((await page.run(versions)).map(([words]) => words).join("|"), /^CurrentFrom [^|]+\|NightlyFrom [^|]+$/);
  await page.press("(b) => b.textContent === 'Go on'");
  assert.equal(await page.run("document.querySelector('.get a').href"), `https://github.com/${first.list}/releases`);
  await give(page, [["new.bin", NEW[0]]]);
  await says(page, /new\.bin.*couldn't compare it.*because GitHub didn't answer/);
  assert.doesNotMatch(await page.run(text), /no file with this checksum|gives no checksum/);
  assert.equal(await page.run(`${go}.disabled`), true);
  await click(page, "Take it as a file of my own");
  await says(page, /new one 9\.1new\.binIt calls itself new one 9\.1\. Nothing was compared, only that the file is whole/);
  await page.press("(b) => b.textContent === 'Go on'");
  assert.match(await page.run(text), /Second slotnew one 9\.1It is new/);
});

test("GitHub is asked again when the owner wants it, and then the file has its place", async () => {
  const { page } = await atChoice([ONE, null], { answers: {} });
  await count(page, 1);
  await card(page, listed[0].name);
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["new.bin", NEW[0]]]);
  await says(page, /couldn't compare it/);
  await page.run(`(window.fetch = async (address) => new Response(JSON.stringify(Object.entries(${JSON.stringify(releases)}).find(([name]) => address.includes(name))[1])), 0)`);
  await click(page, "Ask GitHub again");
  await says(page, /new\.binGitHub has the same checksum for it/);
  assert.doesNotMatch(await page.run(text), /didn't answer/);
});

test("a project without a list takes the file that is left, and nothing is said to be compared", async () => {
  const { page } = await atChoice([ONE, null]);
  await count(page, 2);
  await card(page, night.name);
  await version(page, "Nightly");
  await card(page, free[1].name);
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["full.bin", packed(MINE)], ["b.bin", image("x", 0x9000)]]);
  await says(page, /b\.bin.*no firmware|b\.bin.*not that of an app/i);
  await says(page, /full\.bin.*No checksum says which one this is/);
  await click(page, free[1].name);
  await says(page, /full\.binNothing was compared, only that the file is whole\. Only the firmware in it is used, and not the loader and the partition table/);
  await give(page, [["left.bin", OLD.subarray(0)]]);
  await says(page, /left\.bin.*you didn't choose that one/);
  await give(page, [["left.bin", described("left", "3")]]);
  await says(page, /left\.binNothing was compared/);
  assert.equal(await page.run(`${go}.textContent`), "Go on");
});

test("a file that calls itself another firmware is not taken for the chosen one", async () => {
  const { page } = await atChoice([ONE, null], { answers: {} }), plain = free.find(({ name }) => !listed.some((one) => name.startsWith(one.name)));
  await count(page, 1);
  await card(page, plain.name);
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["wrong.bin", described(listed[0].name, "9.1")]]);
  await says(page, new RegExp(`wrong\\.bin.*It calls itself ${listed[0].name}, and not ${plain.name}`));
  assert.equal(await page.run(`${go}.disabled`), true);
  await click(page, "Take it as a file of my own");
  await says(page, new RegExp(`${listed[0].name}wrong\\.bin.*Nothing was compared`));
});

test("a file has the name that its checksum gives, and one that takes the place of another says so", async () => {
  const { page } = await atChoice([ONE, null]), [first] = listed;
  await count(page, 1);
  await card(page, "A file of your own");
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["mine.bin", NEW[0]]]);
  await says(page, new RegExp(`${first.name} 9\\.1mine\\.binGitHub has the same checksum for it`));
  await page.press("(b) => b.textContent === 'Go on'");
  assert.match(await page.run(text), new RegExp(`Second slot${first.name} 9\\.1It is new`));
  await page.press("(b) => b.textContent === 'Back'");
  await page.press("(b) => b.textContent === 'Back'");
  await count(page, 2);
  await card(page, first.name);
  await card(page, listed[1].name);
  await page.press("(b) => b.textContent === 'Go on'");
  await give(page, [["one.bin", NEW[0]]]);
  await says(page, /one\.binGitHub has the same/);
  await give(page, [["new.bin", NEW[0]]]);
  await says(page, /one\.bin.*It gave its place to new\.bin, which is .* 9\.1/);
});

test("a file with the mark of another model is refused, whether GitHub answered or not", async () => {
  for (const more of [{}, { answers: {} }]) {
    const { page } = await atChoice([ONE, null], more);
    await count(page, 1);
    await card(page, "A file of your own");
    await page.press("(b) => b.textContent === 'Go on'");
    await give(page, [["other.bin", described("other", "1", 0x9000, MARKS.other)]]);
    await says(page, new RegExp(`other\\.bin.*says that it was made for the ${MARKS.otherModel}, and you picked the ${MARKS.model}`));
    assert.equal(await page.run(`${go}.disabled`), true);
  }
});

test("one that was not seen to work is refused under any name, and as one's own too", async () => {
  const { page } = await atChoice([ONE, null]), bad = described(stale.name, stale.version);
  for (const name of [free[1].name, "A file of your own"]) {
    await count(page, 1);
    await card(page, name);
    await page.press("(b) => b.textContent === 'Go on'");
    await give(page, [["bad.bin", bad]]);
    await says(page, /bad\.bin.*was not seen to work with the boot menu\. .+/);
    assert.equal(await page.run(`${go}.disabled`), true);
    await page.press("(b) => b.textContent === 'Back'");
  }
});

test("a firmware that cannot stay leaves only the way without it, and says why", async () => {
  const { page } = await atChoice([ONE, described(stale.name, stale.version)]);
  assert.match(await page.run(text), /second slot was not seen to work/);
  await count(page, 1);
  assert.deepEqual(await page.run("[...document.querySelectorAll('[aria-labelledby=goes] button')].map((b) => b.disabled)"), [true, false]);
  const { page: only } = await atChoice([described(stale.name, stale.version), null]);
  assert.deepEqual(await only.run("[...document.querySelectorAll('.many')].map((b) => b.disabled)"), [true, false]);
});

test("the previous version, and two versions of one firmware", async () => {
  const { page } = await atChoice([ONE, TWO]), previous = `${night.name} 8`;
  await count(page, 2);
  await card(page, night.name);
  await version(page, "Previous");
  assert.equal(await page.run(`${go}.textContent`), "Pick one more");
  await click(page, "Add a second version");
  assert.deepEqual((await page.run(versions)).map(([, off, pressed]) => [off, pressed]), [[false, "true"], [false, "true"], [true, "false"]]);
  await version(page, "Current");
  await card(page, cardsOf.find((one) => !one.list).name);
  await page.press("(b) => b.textContent === 'Go on'");
  assert.equal(await page.run("document.querySelector('.get a').href"), `https://github.com/${night.list}/releases/download/8/${file(night, "8")}`);
  await give(page, [["new.bin", NEW[0]]]);
  await says(page, new RegExp(`new\\.bin.*It is ${night.name} 9\\.1, and you chose ${previous}\\. Give that one`));
  await click(page, "Leave it out");
  await give(page, [["old.bin", OLD]]);
  await says(page, new RegExp(`${previous}old\\.binGitHub has the same checksum for it`));
});

test("the current one that stays cannot be picked again, and an update on trial stops the choice", async () => {
  const { page } = await atChoice([NEW[0], null]);
  await count(page, 1);
  await card(page, night.name);
  assert.deepEqual((await page.run(versions)).map(([words, off, pressed]) => [words.replace(/\d.*|From.*/, ""), off, pressed]), [["CurrentIt is on your reader, and stays", true, "false"], ["Previous", false, "true"], ["Nightly", false, "false"]]);
  await count(page, 2);
  await card(page, night.name);
  assert.equal((await page.run(versions))[0][1], false, "it goes, so it can come again");
  const { page: trial } = await atChoice([ONE, TWO], { states: [[1, 2], [2, 1]] });
  assert.match(await trial.run(text), /No other firmware can go on it now.*has not said yet that it works.*Start it once/);
});
