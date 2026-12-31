// How the relay asks GitHub and what it answers, with a stand-in for GitHub.
import assert from "node:assert/strict";
import { test } from "node:test";
import { MOST } from "../allowed.js";
import { pass } from "../pass.js";
import { broken, BYTES, file, FROM, github, moved, silent, STORE } from "./github.mjs";

const PAGE = "https://page.example";
const listed = [{ repository: "maker/reader", files: ["reader-*-one.bin"] }];
const PATH = "/maker/reader/1/reader-1-one.bin";

async function asks({ path = PATH, origin = PAGE, method = "GET", headers = {}, answers, patience } = {}) {
  const { ask, asked } = github(answers);
  const request = new Request(`https://relay.example${path}`, { method, headers: { ...(origin && { Origin: origin }), ...headers } });
  const answer = await pass(request, { listed, mayAsk: (from) => from === PAGE, ask, patience });
  return { answer, asked };
}

async function refused(asking, status, why, readable = true) {
  const { answer, asked } = await asks(asking);
  assert.deepEqual([answer.status, await answer.text()], [status, why]);
  assert.equal(answer.headers.get("Access-Control-Allow-Origin"), readable ? PAGE : null);
  assert.equal(answer.headers.get("Cache-Control"), "no-store");
  return asked;
}

test("a listed file comes through as it is, for the page alone", async () => {
  const { answer, asked } = await asks();
  assert.equal(answer.status, 200);
  assert.deepEqual(new Uint8Array(await answer.arrayBuffer()), BYTES);
  assert.deepEqual(Object.fromEntries(answer.headers), {
    "access-control-allow-origin": PAGE, "cache-control": "no-store", "content-length": String(BYTES.length), "content-type": "application/octet-stream", vary: "Origin", "x-content-type-options": "nosniff",
  });
  assert.deepEqual(asked.map(({ address }) => address), [FROM, STORE]);
});

test("GitHub is told nothing of the request, and no redirect is followed unseen", async () => {
  const { asked } = await asks({ headers: { Cookie: "a=b", Authorization: "Bearer c", Referer: "https://page.example/d", "User-Agent": "e", Range: "bytes=0-1", "X-Forwarded-For": "192.0.2.1" } });
  assert.equal(asked.length, 2);
  for (const { address, signal, ...rest } of asked) assert.deepEqual(rest, { redirect: "manual", cache: "no-store", headers: { "Accept-Encoding": "identity" } }, address);
});

test("nothing of GitHub's headers goes to the page", async () => {
  const { answer } = await asks({ answers: { [STORE]: file(BYTES, { "Set-Cookie": "a=b", "X-Other": "c", "Content-Type": "text/html", "Access-Control-Allow-Origin": "*" }) } });
  assert.equal(answer.headers.get("Set-Cookie") ?? answer.headers.get("X-Other"), null);
  assert.equal(answer.headers.get("Content-Type"), "application/octet-stream");
  assert.equal(answer.headers.get("Access-Control-Allow-Origin"), PAGE);
});

test("another origin, or none, is refused and may not read why", async () => {
  for (const origin of ["https://example.com", "https://page.example.com", "http://page.example", "https://page.example:444", "null", null]) assert.equal((await refused({ origin }, 403, "origin", false)).length, 0);
});

test("only GET is taken", async () => {
  for (const method of ["HEAD", "POST", "PUT", "DELETE", "OPTIONS", "PATCH"]) {
    const { answer, asked } = await asks({ method });
    assert.deepEqual([answer.status, answer.headers.get("Allow"), asked.length], [405, "GET", 0], method);
  }
});

test("what is not listed is refused before anybody is asked", async () => {
  for (const path of ["/", "/maker/other/1/reader-1-one.bin", "/maker/reader/1/reader-1-two.bin", "/maker/reader/1%2F2/reader-1-one.bin", "/maker/reader/%2e%2e/reader-1-one.bin", `${PATH}?a=b`, "/https://example.com/"])
    assert.equal((await refused({ path }, 400, "not-listed")).length, 0, path);
});

test("a redirect to another host is not followed", async () => {
  for (const to of ["https://example.com/x", "https://release-assets.githubusercontent.com.example.com/x", "http://release-assets.githubusercontent.com/x", "https://github.com/renamed/reader/releases/download/1/reader-1-one.bin"])
    assert.deepEqual((await refused({ answers: { [FROM]: moved(to) } }, 502, "elsewhere")).length, 1, to);
  await refused({ answers: { [FROM]: () => new Response(null, { status: 302 }) } }, 502, "elsewhere");
});

test("a second redirect is not followed", async () => {
  assert.equal((await refused({ answers: { [STORE]: moved(`${STORE}3`) } }, 502, "github")).length, 2);
});

test("a file that is too large, or whose length GitHub does not give, is refused", async () => {
  await refused({ answers: { [STORE]: file(BYTES, { "Content-Length": String(MOST + 1) }) } }, 502, "too-large");
  await refused({ answers: { [STORE]: () => new Response(BYTES) } }, 502, "too-large");
});

test("what GitHub says besides the file is refused", async () => {
  await refused({ answers: { [FROM]: () => new Response("", { status: 404 }) } }, 404, "not-found");
  for (const status of [200, 301, 403, 429, 500]) await refused({ answers: { [FROM]: () => new Response("", { status, headers: { Location: STORE } }) } }, 502, "github");
  for (const status of [206, 403, 404, 503]) await refused({ answers: { [STORE]: () => new Response("x", { status, headers: { "Content-Length": "1" } }) } }, 502, "github");
  await refused({ answers: { [STORE]: file(BYTES, { "Content-Encoding": "gzip" }) } }, 502, "github");
});

test("no answer from GitHub ends the waiting, at the first address and at the second", async () => {
  for (const address of [FROM, STORE]) await refused({ answers: { [address]: silent }, patience: 20 }, 504, "timeout");
  for (const address of [FROM, STORE]) await refused({ answers: { [address]: () => Promise.reject(new TypeError("fetch failed")) } }, 502, "github");
});

test("a file that has begun may take longer than the wait for its beginning", async () => {
  const slow = (init) => new Response(new ReadableStream({ start: (to) => (init.signal.addEventListener("abort", () => to.error(init.signal.reason)), void setTimeout(() => (to.enqueue(BYTES), to.close()), 80)) }), { headers: { "Content-Length": String(BYTES.length) } });
  const { answer } = await asks({ answers: { [STORE]: slow }, patience: 20 });
  assert.equal((await answer.arrayBuffer()).byteLength, BYTES.length);
});

test("a file that breaks off is an error for whoever reads it, and no short file", async () => {
  const { answer } = await asks({ answers: { [STORE]: file(broken()) } });
  assert.equal(answer.status, 200);
  await assert.rejects(answer.arrayBuffer());
});
