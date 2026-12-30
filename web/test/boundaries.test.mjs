// Who may reach the port. A command that did not go through the guard could write a reader.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

const files = ["page", "reader"].flatMap((folder) => readdirSync(new URL(`../${folder}`, import.meta.url)).filter((name) => name.endsWith(".js")).map((name) => `${folder}/${name}`));
const having = (words) => files.filter((file) => words.test(readFileSync(new URL(`../${file}`, import.meta.url), "utf8")));

test("only the reader's own module opens the port, and only through the guard", () => {
  assert.ok(files.length > 8);
  assert.deepEqual(having(/ESPLoader|Transport\b/), ["reader/reader.js"]);
  assert.deepEqual(having(/guard\(new library\.ESPLoader/), ["reader/reader.js"]);
  assert.deepEqual(having(/requestPort|navigator\.serial/), ["page/main.js"]);
  assert.deepEqual(having(/\.getWriter|\.writable|setSignals/), []);
});

test("the page asks one other place, in one module, and nothing else leaves it", () => {
  assert.deepEqual(having(/https:\/\/api\./), ["page/releases.js"]);
  assert.deepEqual(having(/\bfetch\(/), ["page/main.js", "page/releases.js"]);
  assert.deepEqual(having(/XMLHttpRequest|WebSocket|sendBeacon|EventSource|localStorage|document\.cookie|innerHTML/), []);
});
