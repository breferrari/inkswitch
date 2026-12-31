// Stands in for GitHub: takes the place of `fetch`, notes what it was asked, and gives each address the answer that a test names.
export const FROM = "https://github.com/maker/reader/releases/download/1/reader-1-one.bin";
export const STORE = "https://release-assets.githubusercontent.com/asset/1?sig=2";
export const BYTES = new Uint8Array(200000).map((_, at) => at % 251);

export const moved = (to) => () => new Response(null, { status: 302, headers: { Location: to } });
export const file = (body = BYTES, headers = {}) => () => new Response(body, { headers: { "Content-Length": String(BYTES.length), ...headers } });

/** By default the file is there. `answers` has others, by address. */
export function github(answers = {}) {
  const all = { [FROM]: moved(STORE), [STORE]: file(), ...answers };
  const asked = [];
  const ask = async (address, init) => {
    asked.push({ address, ...init });
    if (!all[address]) throw new Error(`nobody was to ask ${address}`);
    return all[address](init);
  };
  return { ask, asked };
}

/** Never answers, and breaks off as a fetch does. */
export const silent = ({ signal }) => new Promise((_, fails) => signal.addEventListener("abort", () => fails(signal.reason)));

/** Gives some bytes and then breaks. */
export const broken = () => {
  let given = false;
  return new ReadableStream({ pull: (to) => (given ? to.error(new Error("gone")) : (to.enqueue(BYTES.slice(0, 1000)), void (given = true))) });
};
