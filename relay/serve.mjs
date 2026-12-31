// Runs the relay for this computer alone, to try it: `node relay/serve.mjs [port]`. Any page of this computer may ask it, and it asks
// the real GitHub. The host's own runtime is another one, so what works here is not yet seen to work there.
import http from "node:http";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";
import { pass } from "./pass.js";
import { projects } from "./projects.mjs";

const mayAsk = (origin) => /^http:\/\/(localhost|127\.0\.0\.1)(:\d{1,5})?$/.test(origin);

/** Gives the server, once it listens. `more` is for the tests, as `pass` takes it. */
export function serve(port = 0, more = {}) {
  const listed = projects();
  const server = http.createServer(async ({ url, method, headers }, response) => {
    // A request that names a whole address, as one to a proxy does, gets no further.
    if (!url.startsWith("/")) return response.writeHead(400).end();
    const request = new Request(`http://127.0.0.1${url}`, { method: method === "GET" ? "GET" : "POST", headers: headers.origin ? { Origin: headers.origin } : {} });
    const answer = await pass(request, { listed, mayAsk, ...more });
    response.writeHead(answer.status, Object.fromEntries(answer.headers));
    // If either end breaks off, the pipeline closes the other. The page then sees a transfer that broke, and never a short file.
    await pipeline(Readable.fromWeb(answer.body), response).catch(() => {});
  });
  return new Promise((listens) => server.listen(port, "127.0.0.1", () => listens(server)));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const server = await serve(Number(process.argv[2] ?? 8125));
  console.log(`http://127.0.0.1:${server.address().port}/`);
}
