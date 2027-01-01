// The built page in a browser: `node web/build.mjs`, then `node --test web/test/*.test.mjs`. PAGE names another folder than web/build, BROWSER the browser.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import http from "node:http";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { serve } from "../serve.mjs";
import { openBrowser } from "./browser.mjs";

const folder = process.env.PAGE ?? fileURLToPath(new URL("../build", import.meta.url));
const html = readFileSync(`${folder}/index.html`, "utf8");
const parts = readdirSync(folder, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => `${e.parentPath}/${e.name}`.slice(folder.length));
const build = JSON.parse(/<script type="application\/json" id="build">(.*?)<\/script>/.exec(html)[1]);
const ready = "document.documentElement.dataset.ready";
const step = "document.getElementById('step').textContent";
const servers = [];
let browser;

const served = async (change) => {
  const server = await serve(folder, 0, change);
  servers.push(server);
  return `http://127.0.0.1:${server.address().port}/`;
};
before(async () => (browser = await openBrowser()));
after(async () => {
  await browser?.close();
  for (const server of servers) server.closeAllConnections(), server.close();
});

test("it starts, and shows its version, its commit and the sums of the files that it carries", async () => {
  const page = await browser.open(await served());
  assert.ok(await page.until(ready), await page.run(step));
  const foot = await page.run("document.getElementById('foot').textContent");
  assert.ok(foot.includes(`Version${build.version}, ${build.commit.slice(0, 10)}`), foot);
  assert.equal(build.images.length, 2);
  for (const { file, sha256 } of build.images) {
    const part = parts.find((name) => name.endsWith(`/${file}`));
    assert.equal(createHash("sha256").update(readFileSync(folder + part)).digest("hex"), sha256);
    assert.ok(foot.includes(sha256));
    assert.ok(await page.run(`[...document.querySelectorAll('#foot a')].some((a) => new URL(a.href).pathname === '${part}')`));
  }
});

test("the drawn menu can be used with the keys of the drawn reader", async () => {
  const page = await browser.open(await served());
  assert.ok(await page.until(ready));
  const key = (role) => `[...document.querySelectorAll('button.key')].find((b) => b.ariaLabel.startsWith('${role}:'))`;
  const press = (role) => page.run(`${key(role)}.click()`);
  const says = (role) => page.run(`${key(role)}.ariaLabel`);
  const second = await page.run("document.querySelectorAll('.screen .row')[1].firstChild.textContent");
  assert.deepEqual([await says("Left"), await says("Power"), await says("Reset"), await says("Home")], ["Left: move", "Power: select", "Reset: restart", "Home: does nothing here"]);
  await press("Home");
  await press("Right");
  assert.equal(await page.run("document.querySelector('.screen .marked').firstChild.textContent"), second);
  await press("Power");
  assert.equal(await page.run(`${key("Power")}.classList.contains('down')`), true);
  assert.ok(await page.until("document.querySelector('.screen .started')"));
  assert.equal(await page.run(`${key("Power")}.classList.contains('down')`), false);
  assert.equal(await page.run("document.querySelector('.screen .started').firstChild.textContent"), second);
  await press("Reset");
  assert.ok(await page.until("document.querySelector('.screen .row')"));
  assert.equal(await page.run("document.querySelectorAll('.reader button:not(.key)').length"), 0);
});

test("a part that was changed does not run, and the page says so by itself", async () => {
  const checked = parts.filter((name) => /\.(js|wasm|css)$/.test(name));
  assert.ok(checked.filter((name) => name.endsWith(".js")).length >= 5);
  await Promise.all(
    checked.map(async (changed) => {
      // Still a whole script, a whole style and a whole module: only the hash tells.
      const more = changed.endsWith(".wasm") ? Buffer.from([0, 2, 1, 120]) : Buffer.from("\n/* changed */");
      const page = await browser.open(await served((path, bytes) => (path === changed ? Buffer.concat([bytes, more]) : bytes)));
      if (changed.endsWith(".css")) {
        assert.ok(await page.until(ready), changed);
        assert.equal(await page.run("getComputedStyle(document.querySelector('.screen')).display"), "block", changed);
        return;
      }
      assert.equal(await page.until(ready, 1500), false, changed);
      assert.match(await page.run(step), /Load it again/, changed);
      assert.equal(await page.run("document.querySelectorAll('.screen').length"), 0, changed);
    }),
  );
});

test("without the hashes of the modules nothing runs, as in a browser that does not know them there", async () => {
  // The policy still names the map as it was served, so what stops the page is the module that came without a hash.
  const page = await browser.open(
    await served((path, bytes) => {
      if (path !== "/") return bytes;
      const map = /<script type="importmap">(.*?)<\/script>/.exec(html)[1];
      const of = (text) => createHash("sha256").update(text).digest("base64");
      return Buffer.from(html.replace(map, "{}").replace(of(map), of("{}")));
    }),
  );
  assert.equal(await page.until(ready, 1500), false);
  assert.match(await page.run(step), /Load it again/);
});

test("it reaches no other place, and runs nothing that is written into it", async () => {
  let asked = 0;
  const other = http.createServer((_, response) => response.writeHead(200, { "Access-Control-Allow-Origin": "*" }).end(String(++asked)));
  await new Promise((listens) => other.listen(0, "127.0.0.1", listens));
  servers.push(other);
  const elsewhere = `http://127.0.0.1:${other.address().port}/`;
  const page = await browser.open(await served());
  assert.ok(await page.until(ready));
  const refused = (code) => page.run(`new Promise((r) => { ${code} })`);
  assert.equal(await refused(`fetch('${elsewhere}').then(() => r('sent'), () => r('refused'))`), "refused");
  assert.equal(await refused(`const i = new Image(); i.onload = () => r('sent'); i.onerror = () => r('refused'); i.src = '${elsewhere}'`), "refused");
  assert.equal(await refused(`const s = document.createElement('script'); s.onload = () => r('ran'); s.onerror = () => r('refused'); s.src = '${elsewhere}'; document.body.append(s)`), "refused");
  assert.equal(await refused(`window.ran = 'no'; const s = document.createElement('script'); s.textContent = "window.ran = 'yes'"; document.body.append(s); r(window.ran)`), "no");
  const worker = parts.find((name) => name.endsWith("/menu.js"));
  assert.equal(await refused(`if (!navigator.serviceWorker) r('refused'); navigator.serviceWorker.register('${worker}').then(() => r('ran'), () => r('refused'))`), "refused");
  assert.equal(asked, 0);
  const allowed = /connect-src ([^;]*)/.exec(html)[1];
  assert.equal(allowed, "'self' https://api.github.com");
});

test("a browser without a serial port is told at once, and gives the link to take along", async () => {
  const page = await browser.open(await served(), "delete Navigator.prototype.serial");
  assert.ok(await page.until(ready));
  assert.match(await page.run(step), /Open this on a computer, in Chrome, Edge or Firefox.*Copy the link/);
});

test("if the browser doesn't copy the link, its address stands there to be taken by hand", async () => {
  const address = await served();
  const page = await browser.open(address, "delete Navigator.prototype.serial; Object.defineProperty(Navigator.prototype, 'clipboard', { get: () => ({ writeText: () => Promise.reject(new Error('no')) }) })");
  assert.ok(await page.until(ready));
  await page.run("document.querySelector('#step .go').click()");
  assert.ok(await page.until("document.querySelector('#step .address')", 5000));
  assert.deepEqual(await page.run("[document.querySelector('.address').textContent, document.querySelector('#step .go').textContent]"), [address, "Copy the link"]);
});

test("a build that is not for the public says so, also when all it has more is the writes that nobody tried", async () => {
  for (const [kind, says] of [[{}, false], [{ untried: true }, true], [{ changed: true }, true], [{ trial: true }, true]]) {
    const as = JSON.stringify({ ...build, changed: false, trial: false, untried: false, ...kind });
    // `untried` loads files that this folder doesn't have, so the footer is drawn from the part itself.
    const page = await browser.open(await served());
    assert.ok(await page.until(ready));
    const about = parts.find((name) => name.endsWith("/page/about.js"));
    const foot = await page.run(`import(${JSON.stringify(about)}).then(({ drawAbout }) => { const place = document.createElement("footer"); drawAbout(place, ${as}, ["one"]); return place.textContent; })`);
    assert.equal(foot.includes("(a trial build)"), says, as);
  }
});

test("it does nothing inside another page", async () => {
  // From the same address, so that the test can look inside.
  const page = await browser.open(await served((path, bytes) => (path === "/" ? Buffer.from(`<iframe src="/index.html"></iframe>`) : bytes)));
  const frame = "document.querySelector('iframe').contentDocument";
  assert.ok(await page.until(`${frame}?.getElementById('step')?.textContent.includes('inside another page')`));
  assert.equal(await page.run(`${frame}.querySelectorAll('.screen').length`), 0);
});
