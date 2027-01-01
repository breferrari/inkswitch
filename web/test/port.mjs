// A serial port for a browser in a test. No browser can be told to use a made USB device, so `navigator.serial` is a stand-in: its port
// sends to the server of the test, which hands the bytes to a chip. The page and its modules know nothing of it.

/** For `serve`: answers the requests of the port. A chip has `receive(bytes)`, and calls its `send(bytes)`. */
export function wired(chip) {
  let open = null;
  chip.send = (bytes) => open?.write(bytes);
  return (request, response) => {
    if (request.url === "/port/from") {
      open = response;
      response.writeHead(200, { "Content-Type": "application/octet-stream", "Cache-Control": "no-store" });
      response.write(Buffer.alloc(1)); // Firefox gives an answer to the page only when a first byte is there. The port drops it.
      return true;
    }
    if (request.url !== "/port/to") return false;
    const parts = [];
    request.on("data", (part) => parts.push(part)).on("end", () => {
      response.writeHead(204).end();
      if (!chip.gone) chip.receive(Buffer.concat(parts));
      if (chip.gone) open?.destroy();
    });
    return true;
  };
}

/** Runs in the page ahead of its own code. `releases` maps a repository to what GitHub answers, and what is not in it fails. */
export const standIn = (releases = {}) => `
  window.did = { asked: [], filters: null, opened: 0, closed: 0 };
  const real = window.fetch.bind(window), releases = ${JSON.stringify(releases)};
  window.fetch = (address, options) => {
    const { href, host } = new URL(address, location.href);
    if (host === location.host) return real(address, options);
    window.did.asked.push({ href, body: options?.body ?? null, credentials: options?.credentials ?? null });
    const found = Object.keys(releases).find((name) => href.includes(name));
    return found !== undefined ? Promise.resolve(new Response(JSON.stringify(releases[found]))) : Promise.reject(new TypeError("no network"));
  };
  const port = {
    readable: null, writable: null,
    getInfo: () => ({ usbVendorId: 0x303a, usbProductId: 0x1001 }),
    async setSignals() {},
    async open() {
      const stop = this.stop = new AbortController();
      const answer = await real("/port/from", { signal: stop.signal });
      let begun = false;
      this.readable = answer.body.pipeThrough(new TransformStream({ transform(bytes, out) {
        if (!begun) bytes = bytes.subarray(1);
        begun = true;
        if (bytes.length) out.enqueue(bytes);
      } }));
      // What is written while a request is on its way goes with the next one: a read answers each packet, and a cable has no requests.
      let waiting = [], sending = false;
      const send = async () => {
        for (sending = true; waiting.length; ) await real("/port/to", { method: "POST", body: new Blob(waiting.splice(0)) });
        sending = false;
      };
      this.writable = new WritableStream({ write(bytes) { waiting.push(bytes.slice()); if (!sending) send().catch(() => {}); } });
      window.did.opened++;
    },
    async close() { this.stop.abort(); this.readable = this.writable = null; window.did.closed++; },
  };
  Object.defineProperty(Navigator.prototype, "serial", { configurable: true, get: () => ({
    async requestPort({ filters }) {
      window.did.filters = filters;
      if (window.nothingChosen) throw new DOMException("No port selected by the user.", "NotFoundError");
      window.did.picked = (window.did.picked ?? 0) + 1;
      return port;
    },
    getPorts: async () => (window.did.picked ? [port] : []),
  }) });
`;
