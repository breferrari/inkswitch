// Puts the page together: `node web/build.mjs`, after the loader and the menu app of this commit are built. The result is the folder web/build, for any static server.
//   --trial        takes a loader and a menu app of another commit. The page then says so
//   --untried      with the writes that were not tried on a reader. Without it none of the files in WRITES is in the page
//   --public       refuses a tree with changes, a trial and the untried. The page for the public is made with it, in CI alone
//   --to <folder>  another folder. What it holds of an earlier page goes
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, posix, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const WEB = join(ROOT, "web");
const IMAGES = [{ title: "Loader", from: "bootloader/build/bootloader/bootloader.bin" }, ...menus()];
// What talks to the chip, from npm at the version of package.json. Its other parts are not in the page. A file with another sum is refused.
const LIBRARY = [
  { as: "reader/esptool.js", from: "esptool-js/bundle.js", sha256: "a19b9baeb7a29aeb497f60aa547c207a975d60d0f6360a3f1d5644d9beec14df" },
  { as: "reader/md5.js", from: "esptool-js/lib/md5.js", sha256: "f26223bec3d0bd83cb5f7976527053cba50e430abb9fc9cc62fcff30638c2814" },
];
// Nothing but what the page is made of, and the lists of releases that the maintainer approved. Each script is named by its hash and
// not by its place, so a part that is changed, or that belongs to another build, does not run. That is no help against somebody who can
// change this policy too: the page itself is trusted as it comes. No worker, so that no old page outlives a corrected one.
const policy = (scripts) =>
  [
    "default-src 'none'",
    `script-src ${scripts.map((sum) => `'${sum}'`).join(" ")} 'wasm-unsafe-eval'`,
    ...["style-src", "font-src"].map((kind) => `${kind} 'self'`),
    "img-src data:",
    "connect-src 'self' https://api.github.com",
    "worker-src 'none'",
    "base-uri 'none'",
    "form-action 'none'",
  ].join("; ");

const run = (program, args, more = {}) => execFileSync(program, args, { cwd: ROOT, encoding: "utf8", ...more });
/** What writes to a reader, and the steps that lead there. */
const WRITES = ["page/restore.js", "page/restoring.js", "page/setting.js", "page/setup.js", "page/writing.js", "reader/gate.js", "reader/writer.js"];
const sum = (bytes, as) => createHash("sha256").update(bytes).digest(as);
const integrity = (bytes) => `sha256-${sum(bytes, "base64")}`;
const stop = (why) => {
  console.error(why);
  process.exit(1);
};

const { values: asked } = parseArgs({ options: { trial: { type: "boolean" }, untried: { type: "boolean" }, public: { type: "boolean" }, to: { type: "string", default: join(WEB, "build") } } });
const commit = run("git", ["rev-parse", "HEAD"]).trim();
const changed = run("git", ["status", "--porcelain"]).trim() !== "";
if (asked.public && asked.untried) stop("A page for the public has nothing that was not tried on a reader.");
if (asked.public && (changed || asked.trial)) stop("A page for the public has no changes that are not committed, and is no trial.");
const parts = new Map(); // the path in the folder, and the bytes

for (const folder of ["page", "reader", "files", "fonts"]) for (const name of readdirSync(join(WEB, folder)).filter((n) => !/\.(md|py)$/.test(n) && (asked.untried || !WRITES.includes(`${folder}/${n}`)))) parts.set(`${folder}/${name}`, readFileSync(join(WEB, folder, name)));
parts.set("style.css", readFileSync(join(WEB, "style.css")));
for (const { as, from, sha256 } of LIBRARY) parts.set(as, library(from, sha256));
parts.set("reader/LICENSES.txt", licences());
const images = IMAGES.map(image);
if (!asked.trial) ofThisTree();
const metadata = rules();

const paths = [ROOT, homedir()].map((path) => path.replace(/\/$/, ""));
for (const [name, bytes] of parts) for (const path of paths) if (bytes.includes(path)) stop(`${name} has a path of this computer in it (${path}).`);

// Named by what is in it, so that a browser never puts an old part beside a new one.
const files = `files-${sum([...parts].map(([name, bytes]) => `${sum(bytes, "hex")} ${name}\n`).sort().join(""), "hex").slice(0, 12)}`;
const scripts = [...parts.keys()].filter((name) => name.endsWith(".js"));
const modules = JSON.stringify({ integrity: Object.fromEntries(scripts.map((name) => [`./${posix.join(files, name)}`, integrity(parts.get(name))])) });
const fill = {
  files,
  modules,
  policy: policy([integrity(modules), ...scripts.map((name) => integrity(parts.get(name)))]),
  style: integrity(parts.get("style.css")),
  main: integrity(parts.get("page/main.js")),
  build: JSON.stringify({ version: metadata.version, library: `esptool-js ${JSON.parse(readFileSync(join(WEB, "node_modules/esptool-js/package.json"))).version}`, commit, changed, trial: images.some((i) => i.other), untried: Boolean(asked.untried), rules: integrity(parts.get("rules/rules_bg.wasm")), images: images.map(({ other, ...told }) => told) }),
};
const page = readFileSync(join(WEB, "index.html"), "utf8").replace(/\{\{(\w+)\}\}/g, (_, name) => fill[name] ?? stop(`index.html asks for ${name}, which is not known.`));

const to = resolve(asked.to);
if (existsSync(to)) {
  const other = readdirSync(to).filter((name) => name !== "index.html" && !/^files-[0-9a-f]{12}$/.test(name));
  if (other.length) stop(`${to} has more in it than a page: ${other.join(", ")}.`);
  rmSync(to, { recursive: true });
}
for (const [name, bytes] of parts) {
  mkdirSync(join(to, files, name, ".."), { recursive: true });
  writeFileSync(join(to, files, name), bytes);
}
writeFileSync(join(to, "index.html"), page);
console.log(`${relative(process.cwd(), to) || "."}: inkswitch ${metadata.version}, commit ${commit.slice(0, 10)}${changed ? ", with changes" : ""}`);
for (const { file, sha256 } of images) console.log(`${sha256}  ${file}`);
if (asked.trial) console.log("A trial: nobody checked that the loader and the menu app are of this commit.");

function library(from, sha256) {
  const path = join(WEB, "node_modules", from);
  if (!existsSync(path)) stop(`${from} is not there. Run \`npm ci --ignore-scripts\` in web/ first.`);
  const bytes = readFileSync(path);
  if (sum(bytes, "hex") !== sha256) stop(`${from} is not the file that was looked at: its SHA-256 is ${sum(bytes, "hex")}.`);
  return bytes;
}

/** The bundle has these packages in it, without their licences. */
function licences() {
  const all = ["esptool-js/LICENSE", "esp-flasher-stub/LICENSE-APACHE", "pako/LICENSE", "atob-lite/LICENSE.md"];
  return Buffer.from(all.map((file) => `${file}\n\n${readFileSync(join(WEB, "node_modules", file), "utf8")}`).join("\n\n"));
}

/** The menu app of each model that inkswitch works on. The one that is built without a word about the reader is in menu/build itself. */
function menus() {
  const models = readFileSync(join(ROOT, "profiles/models.toml"), "utf8").split("[[model]]").slice(1);
  const field = (model, name) => new RegExp(`^${name} = "(.+)"`, "m").exec(model)?.[1];
  return models.filter((model) => field(model, "profile") && !field(model, "why_not")).map((model) => {
    const folder = field(model, "profile"), own = `menu/build/${folder}/inkswitch_menu.bin`, of = `${field(model, "brand")} ${field(model, "name")}`;
    return existsSync(join(ROOT, own)) ? { title: `Menu app, ${of}`, from: own, model: of, as: `inkswitch_menu-${folder}.bin` } : { title: "Menu app", from: "menu/build/inkswitch_menu.bin", model: of };
  });
}

/** The loader or a menu app. The menu app says of which commit it is, and the two are built together. */
function image({ title, from, model, as }) {
  if (!existsSync(join(ROOT, from))) stop(`${from} is not there. Build the loader and the menu app first.`);
  const bytes = readFileSync(join(ROOT, from));
  const file = as ?? posix.basename(from), builtFor = /inkswitch boot menu for the ([ -~]+)/.exec(bytes.toString("latin1"))?.[1];
  if (model && builtFor !== model && !(asked.trial && !builtFor)) stop(`${from} is for ${builtFor ?? "no model that it names"}, and not for the ${model}. AGENTS.md says how to build that one.`);
  parts.set(file, bytes);
  // esp_app_desc_t lies behind the headers of the image and of its first part: 0xABCD5432, and the version 16 bytes on.
  const app = bytes.readUInt32LE(32) === 0xabcd5432;
  const version = app ? bytes.subarray(48, 80).toString("latin1").split("\0")[0] : null;
  const other = app && !(version.length >= 7 && commit.startsWith(version));
  if (other && !asked.trial) stop(`${from} is of ${version}, and this is ${commit.slice(0, 7)}. Build it again, or give --trial.`);
  return { title, file, model, sha256: sum(bytes, "hex"), integrity: integrity(bytes), other };
}

/** The loader does not say of which commit it is. So its build has to say that nothing changed since, or the job of CI that made both. */
function ofThisTree() {
  const note = join(ROOT, "menu/build/built.txt"), [made, ...sums] = existsSync(note) ? readFileSync(note, "utf8").trim().split("\n") : [];
  if (made === commit && images.every(({ sha256 }) => sums.includes(sha256))) return;
  try {
    run("python3", ["tests/emulator/built.py", ...IMAGES.map(({ from }) => from)], { stdio: ["ignore", "ignore", "pipe"] });
  } catch (error) {
    stop(`${error.stderr?.trim() || error.message}\nBuild both again, or give --trial.`);
  }
}

/** The shared rules as WebAssembly, with the JavaScript that calls them. Gives what cargo knows of the crate. */
function rules() {
  const manifest = join(ROOT, "installer/Cargo.toml");
  const known = JSON.parse(run("cargo", ["metadata", "--locked", "--format-version", "1", "--manifest-path", manifest], { maxBuffer: 1 << 28 }));
  const of = (name) => known.packages.find((p) => p.name === name).version;
  const tool = process.env.WASM_BINDGEN ?? "wasm-bindgen";
  let has;
  try {
    has = run(tool, ["--version"]).trim();
  } catch {
    stop(`wasm-bindgen ${of("wasm-bindgen")} is needed. Put it in the PATH, or name it in WASM_BINDGEN.`);
  }
  if (has !== `wasm-bindgen ${of("wasm-bindgen")}`) stop(`This is ${has}, and the crate wants ${of("wasm-bindgen")}.`);
  // Rust writes the paths of its sources into what it builds.
  const cargoHome = process.env.CARGO_HOME ?? join(homedir(), ".cargo");
  const flags = [`--remap-path-prefix=${homedir()}=/home`, `--remap-path-prefix=${cargoHome}=/cargo`, `--remap-path-prefix=${resolve(ROOT)}=/inkswitch`];
  run("cargo", ["build", "--locked", "--profile", "page", "-p", "inkswitch-web", "--target", "wasm32-unknown-unknown", ...(asked.untried ? ["--features", "untried"] : [])], {
    cwd: join(ROOT, "installer"), // where the version of Rust is fixed
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") },
    stdio: ["ignore", "inherit", "inherit"],
  });
  const made = join(known.target_directory, "page-rules");
  rmSync(made, { recursive: true, force: true });
  run(tool, ["--target", "web", "--no-typescript", "--remove-name-section", "--remove-producers-section", "--out-name", "rules", "--out-dir", made, join(known.target_directory, "wasm32-unknown-unknown/page/inkswitch_web.wasm")]);
  for (const name of ["rules.js", "rules_bg.wasm"]) parts.set(`rules/${name}`, readFileSync(join(made, name)));
  return { version: of("inkswitch-web") };
}
