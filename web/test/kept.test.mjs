// What the page keeps in the browser: whole backups, and nothing else. The module of the built page runs alone here, without a reader.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { made, opener } from "./opened.mjs";

const pages = opener();
before(pages.begin);
after(pages.end);

/** A page with the module as `kept`, and two made backups. `inside()` names all that lies in the storage. */
async function opened(from = pages.opened(made())) {
  const page = await from;
  await page.run(`(async () => {
    window.kept = await import(new URL("../files/kept.js", document.querySelector("script[type=module][src]").src));
    window.flash = (first) => new Uint8Array(0x100000).fill(255).fill(first, 0, 9);
    window.inside = async () => {
      const all = [], look = async (folder, path) => { for await (const [name, one] of folder) one.kind === "directory" ? await look(one, path + name + "/") : all.push(name); };
      await look(await navigator.storage.getDirectory(), "");
      return all.sort();
    };
    window.failed = (work) => work.then(() => "kept", ({ kind }) => kind);
    window.spoil = (change) => { const real = FileSystemFileHandle.prototype.createWritable; FileSystemFileHandle.prototype.createWritable = async function (...all) { return change(await real.apply(this, all), this.name); }; };
  })()`);
  return page;
}

test("a backup comes back as it was, and the newest is first", async () => {
  const page = await opened();
  assert.deepEqual(await page.run(`(async () => {
    const one = await kept.keep(flash(1), "first", { at: 1, holds: "one" }), two = await kept.keep(flash(2), "second", { at: 2, holds: "two" });
    const all = await kept.kept(), back = await kept.take(one);
    return [all.map(({ id, at, holds }) => [id === one ? 1 : id === two ? 2 : 0, at, holds]), back.description, back.flash.length, back.flash[0], back.flash[9]];
  })()`), [[[2, 2, "two"], [1, 1, "one"]], "first", 0x100000, 1, 255]);
});

test("one that is deleted is gone, with all its bytes, and the other stays", async () => {
  const page = await opened();
  assert.deepEqual(await page.run(`(async () => {
    const one = await kept.keep(flash(1), "first", { at: 1 }), two = await kept.keep(flash(2), "second", { at: 2 });
    await kept.forget(one);
    return [(await kept.kept()).map(({ id }) => id === two), await inside()];
  })()`), [[true], ["about.json", "description.toml", "flash.bin"]]);
});

test("without room, without leave and with other bytes there is no backup, and nothing is left", async () => {
  const thrown = (kind) => `(real) => ({ write: async () => { throw new DOMException("made up", "${kind}"); }, abort: () => real.abort(), close: () => real.close() })`;
  const cases = [
    [thrown("QuotaExceededError"), "full"],
    [thrown("NotAllowedError"), "refused"],
    [thrown("InvalidStateError"), "failed"],
    [`(real) => ({ write: (bytes) => real.write(bytes.slice(1)), abort: () => real.abort(), close: () => real.close() })`, "differs"],
    [`(real, name) => name === "description.toml" ? { write: async () => { throw new DOMException("made up", "QuotaExceededError"); }, abort: () => real.abort() } : real`, "full"],
  ];
  for (const [change, kind] of cases) {
    const page = await opened();
    assert.deepEqual(await page.run(`(async () => { spoil(${change}); return [await failed(kept.keep(flash(1), "first", { at: 1 })), await kept.kept(), await inside()]; })()`), [kind, [], []], kind);
  }
});

test("a browser that keeps no files says so", async () => {
  const page = await opened();
  assert.equal(await page.run(`(navigator.storage.getDirectory = async () => { throw new DOMException("made up", "SecurityError"); }, failed(kept.keep(flash(1), "first", { at: 1 })))`), "refused");
});

test("what a closed page left is no backup, and goes at the next look", async () => {
  const page = await opened();
  assert.deepEqual(await page.run(`(async () => {
    const whole = await kept.keep(flash(1), "first", { at: 1 });
    const cut = await (await (await navigator.storage.getDirectory()).getDirectoryHandle("backups")).getDirectoryHandle("cut", { create: true });
    const file = await (await cut.getFileHandle("flash.bin", { create: true })).createWritable();
    await file.write(flash(2)); await file.close();
    const before = (await inside()).length, all = await kept.kept();
    return [before, all.map(({ id }) => id === whole), (await inside()).length];
  })()`), [4, [true], 3]);
});

test("a second window that looks in the middle of a backup waits, and takes nothing away", async () => {
  const page = await opened(), second = await opened(page.window());
  await page.run(`(async () => {
    const more = new Promise((done) => (window.go = done));
    const half = new Promise((done) => spoil((real, name) => name !== "flash.bin" ? real : { write: async (bytes) => { await real.write(bytes); done(); await more; }, abort: () => real.abort(), close: () => real.close() }));
    window.going = failed(kept.keep(flash(1), "first", { at: 1 }));
    await half;
  })()`);
  assert.equal(await second.run(`(async () => { window.looking = kept.kept(); return Promise.race([looking.then(() => "looked"), new Promise((done) => setTimeout(() => done("waits"), 500))]); })()`), "waits");
  assert.equal(await page.run("(go(), going)"), "kept");
  assert.deepEqual(await second.run("(async () => [(await looking).length, await inside()])()"), [1, ["about.json", "description.toml", "flash.bin"]]);
});

test("one of which nothing can be said hides no other, and can be taken and deleted", async () => {
  const page = await opened();
  assert.deepEqual(await page.run(`(async () => {
    const good = await kept.keep(flash(1), "first", { at: 1 }), bad = await kept.keep(flash(2), "second", { at: 2 });
    const folder = await (await (await navigator.storage.getDirectory()).getDirectoryHandle("backups")).getDirectoryHandle(bad);
    const file = await (await folder.getFileHandle("about.json")).createWritable();
    await file.write("{"); await file.close();
    const all = await kept.kept(), back = await kept.take(bad);
    await kept.forget(bad);
    return [all.map(({ id, at }) => [id === good ? "good" : id === bad ? "bad" : "?", at]), back.description, (await kept.kept()).length];
  })()`), [[["good", 1], ["bad", 0]], "second", 1]);
});
