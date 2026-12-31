// Passes one file of a release on from GitHub to the page. GitHub does not let another page read these files, and so this is here.
//
// It does: take a GET for a file that allowed.js knows, ask GitHub for it, follow GitHub's one redirect to its own store, and hand the
// bytes on as they come.
// It does not: change, keep or log anything, know who asks, or give GitHub any header, cookie or query of the request. It does not vouch
// for the file either. The page compares it with the checksum in GitHub's own list, so a relay that lies is found out.
// The check of the origin keeps other pages out. It does not keep a program out, which can claim any origin.
import { address, small, stored } from "./allowed.js";

const PATIENCE = 10000; // ms, until GitHub begins to answer. The file itself may take as long as the owner's line needs

/** The answer to a request. `mayAsk` says which origin may read it. The tests give another `ask` than the network, and less `patience`. */
export async function pass(request, { listed, mayAsk, ask = fetch, patience = PATIENCE }) {
  const origin = request.headers.get("Origin");
  if (!origin || !mayAsk(origin)) return refuse(403, "origin");
  const readable = { "Access-Control-Allow-Origin": origin };
  if (request.method !== "GET") return refuse(405, "method", { ...readable, Allow: "GET" });
  const { pathname, search } = new URL(request.url);
  const from = search ? null : address(pathname, listed);
  if (!from) return refuse(400, "not-listed", readable);

  const waiting = new AbortController();
  const late = setTimeout(() => waiting.abort(), patience);
  try {
    const file = await fromGitHub(from, (to) => ask(to, { redirect: "manual", cache: "no-store", headers: { "Accept-Encoding": "identity" }, signal: waiting.signal }));
    if (file.refused) return refuse(...file.refused, readable);
    return new Response(file.body, { headers: { ...ALWAYS, ...readable, "Content-Type": "application/octet-stream", "Content-Length": file.length } });
  } catch {
    return waiting.signal.aborted ? refuse(504, "timeout", readable) : refuse(502, "github", readable);
  } finally {
    clearTimeout(late);
  }
}

/** The file as a stream, or why not. */
async function fromGitHub(from, ask) {
  const sent = await ask(from);
  await sent.body?.cancel();
  if (sent.status === 404) return { refused: [404, "not-found"] };
  if (sent.status !== 302) return { refused: [502, "github"] };
  const to = sent.headers.get("Location");
  if (!stored(to)) return { refused: [502, "elsewhere"] };

  const file = await ask(to);
  const length = file.headers.get("Content-Length");
  const why = file.status !== 200 || !file.body || file.headers.has("Content-Encoding") ? "github" : small(length) ? null : "too-large";
  if (!why) return { body: file.body, length };
  await file.body?.cancel();
  return { refused: [502, why] };
}

// An answer is for one origin and one time, and is never drawn or run by a browser.
const ALWAYS = { "Cache-Control": "no-store", Vary: "Origin", "X-Content-Type-Options": "nosniff" };
const refuse = (status, why, headers) => new Response(why, { status, headers: { ...ALWAYS, ...headers, "Content-Type": "text/plain" } });
