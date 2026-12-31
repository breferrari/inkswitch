// The list that the relay gets, against profiles/releases.toml, and what the host gets.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { address, PAGE } from "../allowed.js";
import { projects } from "../projects.mjs";

const root = new URL("../../", import.meta.url);
const text = readFileSync(new URL("profiles/releases.toml", root), "utf8");
const values = (file, keys) => [...readFileSync(new URL(`profiles/${file}`, root), "utf8").matchAll(new RegExp(`^(?:${keys}) = "(.+)"`, "gm"))].map((found) => found[1]);

test("each project that is listed names a document that is there", () => {
  const documents = values("releases.toml", "relay");
  assert.ok(documents.length > 0);
  assert.equal(projects().length, documents.length);
  for (const document of documents) assert.ok(existsSync(new URL(document, root)), document);
});

test("a firmware without the line is not listed, though it has a list of releases", () => {
  assert.deepEqual(projects(text.replace(/^relay = .*\n/gm, "")), []);
});

test("a line that is written in another way is refused, and not left out", () => {
  const one = '[[firmware]]\nname = "A"\nlist = "a/b"\nfiles = { "M" = "x-*.bin", "N" = "https://example.com" }\nrelay = "docs/a.md"\n[[firmware.seen]]\nlist = 1\n';
  assert.deepEqual(projects(one), [{ repository: "a/b", files: ["x-*.bin"] }]);
  for (const [from, to] of [['"a/b"', "'a/b'"], ['"a/b"', '"a/b/c"'], ['list = "a/b"', ""], ['"docs/a.md"', "true"], ['relay =', '"relay" ='], ['"x-*.bin"', '"https://example.com/x"'], [/\{(.*)\}/, "[$1]"]])
    assert.throws(() => projects(one.replace(from, to)), /releases\.toml/, String(to));
});

test("the files that were seen to work under a listed project can be asked for", () => {
  const known = projects();
  for (const { repository, files } of known) for (const pattern of files) assert.ok(address(`/${repository}/2.1.0/${pattern.replace("*", "2.1.0")}`, known), pattern);
});

test("no firmware and no model is named in the relay itself", () => {
  const names = [...values("releases.toml", "name|list"), ...values("models.toml", "brand|name")].filter((name) => !["Reader", "Sticky"].includes(name));
  assert.ok(names.length > 15);
  const files = ["", "test/"].flatMap((folder) => readdirSync(new URL(`relay/${folder}`, root)).filter((name) => /\.(js|mjs|toml)$/.test(name)).map((name) => new URL(`relay/${folder}${name}`, root)));
  assert.ok(files.length > 8);
  for (const file of files) for (const name of names) assert.ok(!new RegExp(`(?<![\\w.])${name.replace(/[.+]/g, "\\$&")}(?!\\w)`, "i").test(readFileSync(file, "utf8")), `${file} names ${name}`);
});

test("what the host gets has the list, answers the page, and knows no page of this computer", async () => {
  execFileSync(process.execPath, [fileURLToPath(new URL("relay/build.mjs", root))]);
  const built = new URL("relay/build/", root);
  assert.deepEqual(readdirSync(built).sort(), ["allowed.js", "listed.js", "pass.js", "worker.js"]);
  assert.deepEqual((await import(pathToFileURL(fileURLToPath(new URL("listed.js", built))))).listed, projects());
  const { default: worker } = await import(pathToFileURL(fileURLToPath(new URL("worker.js", built))));
  const status = async (origin) => (await worker.fetch(new Request("https://relay.example/", { headers: { Origin: origin } }))).status;
  assert.deepEqual([await status(PAGE), await status("http://localhost:8124"), await status("http://127.0.0.1:8124")], [400, 403, 403]);
});

test("the host is told to keep no logs, and to give it no address of its own accord", () => {
  const told = readFileSync(new URL("relay/wrangler.toml", root), "utf8");
  assert.doesNotMatch(told, /^\s*(enabled|persist|invocation_logs|workers_dev|preview_urls|send_metrics) = true/m);
  for (const line of ["[observability]\nenabled = false", "workers_dev = false", "preview_urls = false", "invocation_logs = false"]) assert.ok(told.includes(line), line);
});
