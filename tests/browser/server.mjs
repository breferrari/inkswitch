// Serves the files that a page names to this computer alone.
import { readFile } from "node:fs/promises";
import http from "node:http";

const KINDS = { html: "text/html; charset=utf-8", js: "text/javascript", css: "text/css" };
// The browser itself holds the page to this, and the page says it too, for another server. frame-ancestors works from here alone: nothing from another place, and no way to send anything.
const POLICY = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'";

/** The first of the `files` is the page. */
export function serve(files, port) {
  const server = http.createServer(async (request, response) => {
    const name = request.url === "/" ? files[0] : request.url.slice(1);
    if (!files.includes(name)) return response.writeHead(404).end();
    const body = await readFile(new URL(name, import.meta.url));
    response.writeHead(200, { "Content-Type": KINDS[name.split(".").at(-1)], "Content-Security-Policy": POLICY, "Cache-Control": "no-store" }).end(body);
  });
  server.listen(port, "127.0.0.1", () => console.log(`http://localhost:${server.address().port}/`));
}
