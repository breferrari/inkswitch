// Puts together what the host gets, in relay/build: `node relay/build.mjs`. It puts nothing online.
import { cpSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { projects } from "./projects.mjs";

const to = new URL("build/", import.meta.url);
const listed = projects();
rmSync(to, { recursive: true, force: true });
mkdirSync(to);
for (const name of ["worker.js", "pass.js", "allowed.js"]) cpSync(new URL(name, import.meta.url), new URL(name, to));
writeFileSync(new URL("listed.js", to), `// Made by relay/build.mjs from profiles/releases.toml.\nexport const listed = ${JSON.stringify(listed, null, 2)};\n`);
console.log(`relay/build: ${listed.map(({ repository, files }) => `${repository} (${files.join(", ")})`).join("; ")}`);
