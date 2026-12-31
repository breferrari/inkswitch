// Puts the first page together, which says that the installer is coming: `node web/soon.mjs [folder]`. The result is web/build-soon, for any static server.
// It takes the parts of the installer that draw, and nothing that asks for a port or for another place.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const WEB = fileURLToPath(new URL(".", import.meta.url));
const PARTS = ["style.css", "fonts", "icons", "soon/main.js", "page/drawn-reader.js", "page/shape.js", "page/keys.js", "page/menu.js", "page/element.js"];
const read = (path) => readFileSync(join(WEB, path), "utf8");

/** The entries of a file in profiles/, as text. The rules check the files as a whole. */
const texts = (file, kind) => read(`../profiles/${file}`).split(`[[${kind}]]`).slice(1);
/** The plain values of an entry. */
const entry = (text) => (key) => new RegExp(`^${key} = "(.+)"`, "m").exec(text)?.[1];

const picked = texts("models.toml", "model").find((text) => entry(text)("profile")), model = entry(picked);
/** The shape of the reader, in the form that the rules give it to the installer. */
const numbers = (key) => JSON.parse(new RegExp(`^${key} = (\\[.+\\])$`, "m").exec(picked)[1]);
const keys = [...picked.matchAll(/\{ (role = .+) \}/g)].map(([, text]) => JSON.parse(`{${text.replace(/(\w+) = /g, '"$1": ')}}`));
const shape = {
  body: numbers("body"),
  corner: Number(/^corner = (.+)$/m.exec(picked)?.[1]) || undefined,
  screen: numbers("screen"),
  keys: keys.map(({ role, edge, at, long, front, touch }) => ({ role, on: edge ?? (front ? "front" : "touch"), place: edge ? [at, long] : (front ?? touch) })),
};
const firmwares = texts("releases.toml", "firmware").map(entry).filter((value) => value("channel") === "release");
const names = firmwares.map((value) => value("name"));
const rows = firmwares.slice(0, 2).map((value) => ({ name: value("name"), version: value("version") }));
const escaped = (text) => text.replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`);
const ADDRESS = "https://inkswitch.brennoferrari.com/";
const fill = {
  address: ADDRESS,
  about: escaped(`Keep two firmwares on one e-ink reader, custom or original, and pick one in a menu when it starts. Works with ${new Intl.ListFormat("en").format(names)}.`),
  logo: /<svg [^>]*class="logo".*?<\/svg>/s.exec(read("index.html"))[0],
  rows: escaped(JSON.stringify(rows)),
  shape: escaped(JSON.stringify(shape)),
  model: escaped(`${model("brand")} ${model("name")}`),
  names: escaped(new Intl.ListFormat("en").format(names)),
};

const to = resolve(process.argv[2] ?? join(WEB, "build-soon"));
rmSync(to, { recursive: true, force: true });
mkdirSync(to, { recursive: true });
for (const part of PARTS) cpSync(join(WEB, part), join(to, part), { recursive: true });
writeFileSync(join(to, "index.html"), read("soon/index.html").replace(/\{\{(\w+)\}\}/g, (_, name) => fill[name]));
// Some browsers look for an icon at these two places and not at the ones that the page names.
cpSync(join(WEB, "icons/favicon.ico"), join(to, "favicon.ico"));
cpSync(join(WEB, "icons/touch.png"), join(to, "apple-touch-icon.png"));
writeFileSync(join(to, "robots.txt"), `User-agent: *\nAllow: /\nSitemap: ${ADDRESS}sitemap.xml\n`);
writeFileSync(join(to, "sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${ADDRESS}</loc></url></urlset>\n`);
console.log(to);
