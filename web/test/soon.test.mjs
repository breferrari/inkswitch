// The first page, which says that the installer is coming.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { serve } from "../serve.mjs";
import { openBrowser } from "./browser.mjs";

const folder = mkdtempSync(join(tmpdir(), "soon-"));
let browser, server, asked;
before(async () => {
  execFileSync(process.execPath, [fileURLToPath(new URL("../soon.mjs", import.meta.url)), join(folder, "inkswitch")]);
  asked = [];
  server = await serve(folder, 0, undefined, ({ url }) => void asked.push(url));
  browser = await openBrowser();
});
after(async () => {
  await browser?.close();
  server?.closeAllConnections();
  server?.close();
  rmSync(folder, { recursive: true });
});

test("it draws the reader under a path of another site, and its menu can be tried", async () => {
  const page = await browser.open(`http://127.0.0.1:${server.address().port}/inkswitch/`);
  assert.ok(await page.until("document.querySelectorAll('.screen .row').length === 2", 10000));
  assert.match(await page.run("document.body.textContent"), /Coming soon: the installer.*command line does it today/s);
  await page.run("[...document.querySelectorAll('button.key')].find((key) => key.ariaLabel.startsWith('Power')).click()");
  assert.ok(await page.until("document.querySelector('.caption').textContent.includes('Reset')", 10000));
  assert.deepEqual(asked.filter((url) => !url.startsWith("/inkswitch/") && url !== "/favicon.ico"), []);
  assert.equal(await page.run("document.fonts.ready.then(() => [...document.fonts].some((font) => font.status === 'loaded'))"), true);
});

test("its reader has the shape that the rules give to the installer", async () => {
  const built = process.env.PAGE ?? fileURLToPath(new URL("../build", import.meta.url));
  const rules = join(built, readdirSync(built, { recursive: true }).find((name) => name.endsWith("rules.js")));
  const { default: init, models } = await import(pathToFileURL(rules));
  await init({ module_or_path: readFileSync(rules.replace(/\.js$/, "_bg.wasm")) });
  const { body, corner, screen, keys } = models().find(({ works }) => works).shape;
  const given = { body: [...body], corner, screen: [...screen], keys: keys.map(({ role, on, place }) => ({ role, on, place: [...place] })) };
  const page = await browser.open(`http://127.0.0.1:${server.address().port}/inkswitch/`);
  assert.deepEqual(JSON.parse(await page.run("document.getElementById('reader').dataset.shape")), JSON.parse(JSON.stringify(given)));
});

test("a key goes in under a pointer, and a reader whose shape is not known has no keys", async () => {
  const page = await browser.open(`http://127.0.0.1:${server.address().port}/inkswitch/`);
  assert.ok(await page.until("document.querySelectorAll('button.key').length > 3", 10000));
  assert.equal(await page.run("(() => { const key = document.querySelector('button.key'); key.dispatchEvent(new PointerEvent('pointerdown')); return key.classList.contains('down'); })()"), true);
  assert.ok(await page.until("!document.querySelector('.key.down')", 2000));
  await page.run("import('./page/drawn-reader.js').then(({ DrawnReader }) => new DrawnReader(document.getElementById('reader')).later(undefined, 'Another'))");
  assert.deepEqual(await page.run("[document.querySelectorAll('.case .key').length, document.querySelector('.screen .title').textContent, document.querySelector('.screen').getBoundingClientRect().width > 100]"), [0, "Another", true]);
});

test("its icons are there where the page links to them", () => {
  const links = [...readFileSync(join(folder, "inkswitch/index.html"), "utf8").matchAll(/icon" href="([^"]+)"/g)].map((found) => found[1]);
  assert.equal(links.length, 3);
  for (const link of links) assert.match(readFileSync(join(folder, "inkswitch", link), "latin1"), link.endsWith(".svg") ? /^<svg / : /^\x89PNG/);
  assert.match(readFileSync(join(folder, "inkswitch/favicon.ico"), "latin1"), /^\0\0\x01\0/);
  assert.match(readFileSync(join(folder, "inkswitch/apple-touch-icon.png"), "latin1"), /^\x89PNG/);
});

test("a search engine and a shared link get a title, a description, the address and a picture that is there", () => {
  const html = readFileSync(join(folder, "inkswitch/index.html"), "utf8");
  const about = /<meta name="description" content="([^"]+)">/.exec(html)[1];
  assert.ok(about.length > 80 && about.length <= 160, `${about.length}: ${about}`);
  const address = /<link rel="canonical" href="([^"]+)">/.exec(html)[1];
  assert.equal(/og:image" content="([^"]+)"/.exec(html)[1], `${address}icons/card.png`);
  const card = readFileSync(join(folder, "inkswitch/icons/card.png"));
  assert.deepEqual([card.readUInt32BE(16), card.readUInt32BE(20)], [1200, 630]);
  assert.equal(JSON.parse(/ld\+json">(.+?)<\/script>/.exec(html)[1]).url, address);
  for (const file of ["robots.txt", "sitemap.xml"]) assert.ok(readFileSync(join(folder, "inkswitch", file), "utf8").includes(address), file);
});

test("the licences of its fonts are there where the page links to them", () => {
  const links = [...readFileSync(join(folder, "inkswitch/index.html"), "utf8").matchAll(/href="(fonts\/[^"]+)"/g)].map((found) => found[1]);
  assert.equal(links.length, 2);
  for (const link of links) assert.match(readFileSync(join(folder, "inkswitch", link), "utf8"), /Copyright/);
});

test("nothing is left to fill in, and it can ask for no port and no other place", () => {
  const files = readdirSync(join(folder, "inkswitch"), { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name));
  for (const file of files.filter((name) => /\.(js|html|css)$/.test(name))) {
    const text = readFileSync(file, "utf8");
    assert.doesNotMatch(text, /\{\{|undefined|navigator\.|\bfetch\(|https?:\/\/(?!github\.com\/breferrari["\/]|(inkswitch\.)?brennoferrari\.com["\/]|schema\.org")/, file);
  }
});
