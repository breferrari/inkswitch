// Principle V: no model and no firmware is named in what the page runs. The names are those of profiles/, so a new one there is held too.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const values = (file, keys) => [...readFileSync(new URL(`../../profiles/${file}`, import.meta.url), "utf8").matchAll(new RegExp(`^(?:${keys}) = "(.+)"`, "gm"))].map((found) => found[1]);
const names = [...new Set([...values("models.toml", "brand|name"), ...values("releases.toml", "name")])];
// Words that mean something else in the code. Their brand is held.
const WORDS = ["Reader", "Sticky"];

test("no model and no firmware is named in the page or in what gives it the rules", () => {
  assert.ok(names.length > 15);
  const files = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", "web", "installer/web"], { cwd: root, encoding: "utf8" }).trim().split("\n");
  const read = files.filter((file) => /\.(js|mjs|rs|html|css)$/.test(file));
  assert.ok(read.length > 8);
  for (const file of read) {
    const text = readFileSync(`${root}/${file}`, "utf8");
    for (const name of names.filter((n) => !WORDS.includes(n))) assert.ok(!new RegExp(`(?<![\\w.])${name.replace(/[.+]/g, "\\$&")}(?!\\w)`, "i").test(text), `${file} names ${name}`);
  }
});
