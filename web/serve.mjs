// Serves a folder to this computer alone, as any static server would: `node web/serve.mjs [folder] [port]`.
import { readFile } from "node:fs/promises";
import http from "node:http";
import { extname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const KINDS = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".woff2": "font/woff2" };

/** For the tests, `change` may give other bytes for a path, and `also` may answer a request itself and say so. Gives the server, once it listens. */
export function serve(folder, port = 0, change = (_, bytes) => bytes, also = () => false) {
  const root = resolve(folder);
  const server = http.createServer(async (request, response) => {
    if (also(request, response)) return;
    const path = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    const file = join(root, path.endsWith("/") ? `${path}index.html` : path);
    const bytes = file.startsWith(root + sep) ? await readFile(file).catch(() => null) : null;
    if (!bytes) return response.writeHead(404).end();
    response.writeHead(200, { "Content-Type": KINDS[extname(file)] ?? "application/octet-stream", "Cache-Control": "no-store" }).end(change(path, bytes));
  });
  return new Promise((listens) => server.listen(port, "127.0.0.1", () => listens(server)));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const server = await serve(process.argv[2] ?? fileURLToPath(new URL("build", import.meta.url)), Number(process.argv[3] ?? 8124));
  console.log(`http://localhost:${server.address().port}/`);
}
