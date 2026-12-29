// Makes the flash for the page that writes, or looks at it afterwards: `node tests/browser/written.mjs make|check <file>`
import { readFileSync, writeFileSync } from "node:fs";
import { SECTOR } from "./gate.js";
import { after, before } from "./wanted.js";

const [what, file] = process.argv.slice(2);
if (what === "make" && file) writeFileSync(file, before(), { flag: "wx" });
else if (what === "check" && file) {
  const found = readFileSync(file), wanted = Buffer.from(after()), other = [];
  for (let at = 0; at < wanted.length; at += SECTOR) if (!found.subarray(at, at + SECTOR).equals(wanted.subarray(at, at + SECTOR))) other.push(`0x${at.toString(16)}`);
  console.log(found.length === wanted.length && !other.length ? "every byte is as wanted" : `${found.length} bytes, and ${other.length} sectors are not as wanted, from ${other[0]}`);
  process.exitCode = found.length === wanted.length && !other.length ? 0 : 1;
} else { console.error("say make or check, and a file"); process.exitCode = 2; }
