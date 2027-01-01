// Who may reach the port. A command that did not go through the guard could write a reader.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

const files = ["page", "reader", "files"].flatMap((folder) => readdirSync(new URL(`../${folder}`, import.meta.url)).filter((name) => name.endsWith(".js")).map((name) => `${folder}/${name}`));
const having = (words) => files.filter((file) => words.test(readFileSync(new URL(`../${file}`, import.meta.url), "utf8")));

test("only the reader's own module opens the port, and only through the guard", () => {
  assert.ok(files.length > 8);
  assert.deepEqual(having(/ESPLoader|Transport\b/), ["reader/reader.js"]);
  assert.deepEqual(having(/guard\(new library\.ESPLoader/), ["reader/reader.js"]);
  assert.deepEqual(having(/requestPort|navigator\.serial/), ["page/main.js"]);
  assert.deepEqual(having(/\.getWriter|\.writable|setSignals/), []);
});

test("files are written only into the browser's own storage, by one module, and no folder of the owner is asked for", () => {
  assert.deepEqual(having(/createWritable|navigator\.storage/), ["files/storage.js"]);
  assert.deepEqual(having(/showDirectoryPicker|showSaveFilePicker|showOpenFilePicker/), []);
  assert.deepEqual(having(/createObjectURL/), ["files/download.js"]);
  assert.deepEqual(having(/\.(entries|values|keys)\(\)|removeEntry/), ["files/storage.js"]);
});

test("only why a connection or a backup ended goes to the console", () => {
  const all = having(/console\./);
  assert.deepEqual(all, ["page/goingon.js", "page/main.js", "page/save.js", "page/setup.js", "page/writing.js"]);
  for (const name of all) for (const line of readFileSync(new URL(`../${name}`, import.meta.url), "utf8").match(/console\.[^;]*;/g)) assert.match(line, /^console\.error\((error|end\.failed)\);$/);
});

test("the page asks one other place, in one module, and nothing else leaves it", () => {
  assert.deepEqual(having(/https:\/\/api\./), ["page/releases.js"]);
  assert.deepEqual(having(/\bfetch\(/), ["page/main.js", "page/releases.js", "page/setup.js"]);
  assert.deepEqual(having(/XMLHttpRequest|WebSocket|sendBeacon|EventSource|localStorage|sessionStorage|indexedDB|caches\b|document\.cookie|innerHTML/), []);
});
