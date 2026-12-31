// What the relay passes on, without a network.
import assert from "node:assert/strict";
import { test } from "node:test";
import { address, MOST, small, stored } from "../allowed.js";

const listed = [
  { repository: "maker/reader", files: ["reader-*-one.bin"] },
  { repository: "other/ink.2", files: ["ink-v*.bin", "plain.bin"] },
];
const is = (path) => address(path, listed);

test("a file of a listed project has its address at GitHub, and nothing else is in it", () => {
  assert.equal(is("/maker/reader/2.1.0/reader-2.1.0-one.bin"), "https://github.com/maker/reader/releases/download/2.1.0/reader-2.1.0-one.bin");
  assert.equal(is("/other/ink.2/v3/ink-v3.bin"), "https://github.com/other/ink.2/releases/download/v3/ink-v3.bin");
  assert.equal(is("/other/ink.2/v3/plain.bin"), "https://github.com/other/ink.2/releases/download/v3/plain.bin");
});

test("a plus is taken as it is and escaped, and goes to GitHub escaped", () => {
  const to = "https://github.com/maker/reader/releases/download/2.1.0%2Bab/reader-2.1.0%2Bab-one.bin";
  assert.equal(is("/maker/reader/2.1.0+ab/reader-2.1.0+ab-one.bin"), to);
  assert.equal(is("/maker/reader/2.1.0%2Bab/reader-2.1.0%2Bab-one.bin"), to);
});

test("another repository is refused, also one that looks like a listed one", () => {
  for (const repository of ["maker/other", "other/reader", "Maker/reader", "maker/reader2", "maker/reader.git", "xmaker/reader", "other/inkx2", "maker", "/reader", "maker/", "maker%2Freader/x"])
    assert.equal(is(`/${repository}/2.1.0/reader-2.1.0-one.bin`), null, repository);
});

test("a file name of another project, or of none, is refused", () => {
  for (const file of ["reader-2.1.0-two.bin", "ink-v3.bin", "LICENSE", "reader-2.1.0-one.bin.txt", "xreader-2.1.0-one.bin", "reader-one.bin", "reader-*-one.bin", "", "plain.bin"])
    assert.equal(is(`/maker/reader/2.1.0/${file}`), null, file);
  assert.equal(is("/other/ink.2/v3/plain.binx"), null);
});

test("no way leads out of the release: slashes, dots, escapes and odd letters", () => {
  const name = "reader-1-one.bin";
  for (const path of [
    "", "/", name, `maker/reader/1/${name}`, `//maker/reader/1/${name}`, `/maker/reader/1/${name}/`, `/maker/reader//${name}`, `/maker/reader/1/2/${name}`,
    `/maker/reader/../${name}`, `/maker/reader/./${name}`, `/maker/reader/.x/${name}`, `/maker/reader/%2e%2e/${name}`, `/maker/reader/%2E/${name}`,
    `/maker/reader/1%2F..%2F..%2Fx/${name}`, `/maker/reader/1%2f2/${name}`, `/maker/reader/1%5C2/${name}`, `/maker/reader/1\\2/${name}`, `/maker/reader/1%252F2/${name}`,
    "/maker/reader/1/reader-..%2F..%2Fx-one.bin", "/maker/reader/1/reader-/../x-one.bin", "/maker/reader/1/reader-%00-one.bin", "/maker/reader/1/reader-\n-one.bin", `/maker/reader/1/${name}\n`,
    "/maker/reader/1/reader-?x-one.bin", "/maker/reader/1/reader-#x-one.bin", "/maker/reader/1/reader-@x-one.bin", "/maker/reader/1/reader-:x-one.bin", "/maker/reader/1/reader- x-one.bin", "/maker/reader/1/reader-é-one.bin", `/maker/reader/1%2b/${name}`,
    `/https://github.com/maker/reader/1/${name}`,
  ]) assert.equal(is(path), null, JSON.stringify(path));
});

test("a pattern with more than one star is read from left to right, and no letter counts twice", () => {
  const all = [{ repository: "a/b", files: ["x-*-y-*-z", "aba*aba"] }];
  assert.ok(address("/a/b/1/x-1-y-2-z", all));
  assert.equal(address("/a/b/1/x-1-y-z", all), null);
  assert.equal(address("/a/b/1/x-1-z", all), null);
  assert.equal(address("/a/b/1/ababa", all), null);
});

test("only GitHub's store of release files is followed", () => {
  assert.ok(stored("https://release-assets.githubusercontent.com/github-production-release-asset/1/2?sig=3"));
  for (const to of [null, "", "/x", "https://example.com/", "http://release-assets.githubusercontent.com/x", "https://release-assets.githubusercontent.com.example.com/x", "https://release-assets.githubusercontent.com@example.com/x", "https://release-assets.githubusercontent.com:444/x", "https://raw.githubusercontent.com/x", "https://github.com/x", "//release-assets.githubusercontent.com/x"])
    assert.equal(stored(to), false, String(to));
});

test("a length has to be there, and not more than the most", () => {
  assert.ok(small("1") && small(String(MOST)));
  for (const length of [null, "", "0", "-1", "1e3", "0x10", " 5", "5, 5", String(MOST + 1), "9".repeat(30)]) assert.equal(small(length), false, String(length));
});
