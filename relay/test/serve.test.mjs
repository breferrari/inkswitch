// The relay over HTTP on this computer, with a stand-in for GitHub.
import assert from "node:assert/strict";
import { once } from "node:events";
import http from "node:http";
import { after, before, test } from "node:test";
import { projects } from "../projects.mjs";
import { serve } from "../serve.mjs";
import { broken, BYTES, file, moved, STORE } from "./github.mjs";

const [{ repository, files }] = projects();
const PATH = `/${repository}/1/${files[0].replace("*", "1")}`;
const PAGE = "http://localhost:8124";
let server, answers;
before(async () => (server = await serve(0, { ask: async (to) => (to === STORE ? answers() : moved(STORE)()) })));
after(() => (server.closeAllConnections(), server.close()));
const at = (path) => `http://127.0.0.1:${server.address().port}${path}`;
const get = (path, origin = PAGE) => fetch(at(path), { headers: { Origin: origin } });

test("a page of this computer gets the file with its length", async () => {
  answers = file();
  const answer = await get(PATH);
  assert.deepEqual([answer.status, answer.headers.get("Access-Control-Allow-Origin"), answer.headers.get("Content-Length")], [200, PAGE, String(BYTES.length)]);
  assert.deepEqual(new Uint8Array(await answer.arrayBuffer()), BYTES);
});

test("a page of another computer does not", async () => {
  for (const origin of ["https://example.com", "http://localhost.example.com", "http://127.0.0.1.example.com:80", "https://localhost:8124"]) assert.equal((await get(PATH, origin)).status, 403, origin);
});

test("a transfer that breaks is an error, and the next one works", async () => {
  answers = file(broken());
  await assert.rejects(get(PATH).then((answer) => answer.arrayBuffer()));
  answers = file();
  assert.equal((await get(PATH)).status, 200);
});

test("when the page goes away, GitHub is let go too", async () => {
  let gone;
  const left = new Promise((told) => (gone = told));
  answers = file(new ReadableStream({ start: (to) => to.enqueue(BYTES.slice(0, 1000)), cancel: gone }));
  const leaves = new AbortController();
  const answer = await fetch(at(PATH), { headers: { Origin: PAGE }, signal: leaves.signal });
  await answer.body.getReader().read();
  leaves.abort();
  await left;
});

test("paths come through as they were sent, and a whole address is no path", async () => {
  const raw = async (path, method = "GET") => {
    const [answer] = await once(http.request({ port: server.address().port, host: "127.0.0.1", path, method, headers: { Origin: PAGE } }).end(), "response");
    answer.resume();
    return answer.statusCode;
  };
  answers = file();
  assert.equal(await raw(PATH), 200);
  for (const path of [PATH.replace("/1/", "/%2e%2e/"), PATH.replace("/1/", "/1%2F2/"), PATH.replace("/1/", "/../"), `/${PATH}`, `${PATH}?x`, "http://example.com/", "example.com:443"]) assert.equal(await raw(path), 400, path);
  assert.equal(await raw(PATH, "OPTIONS"), 405);
});
