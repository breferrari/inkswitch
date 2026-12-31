// Reads which projects the relay passes files on for, from profiles/releases.toml: those with a "relay" line, which names the document
// that has what their licence allows. It reads the few lines it needs, and refuses one that is written in another way.
import { readFileSync } from "node:fs";

const FILE = new URL("../profiles/releases.toml", import.meta.url);

/** For each project its repository at GitHub, and the patterns of its files. */
export function projects(text = readFileSync(FILE, "utf8")) {
  return text.split(/^\[\[firmware\]\]$/m).slice(1).flatMap((all) => {
    const lines = all.split(/^\[/m)[0].split("\n");
    const one = (key, form) => {
      const line = lines.find((l) => new RegExp(`^\\s*["']?${key}["']?\\s*=`).test(l));
      const found = line?.match(form);
      if (line && !found) throw new Error(`profiles/releases.toml: "${line}" is not written as the relay reads it`);
      return found?.[1];
    };
    if (!one("relay", /^relay = "(docs\/[\w./-]+\.md)"$/)) return [];
    const repository = one("list", /^list = "([\w-]+\/[\w.-]+)"$/);
    const files = [...(one("files", /^files = \{ ("[^"]+" = "[^"]+"(?:, "[^"]+" = "[^"]+")*) \}$/) ?? "").matchAll(/"[^"]+" = "([^"]+)"/g)].map((found) => found[1]).filter((file) => !file.includes("://"));
    if (!repository || !files.length) throw new Error("profiles/releases.toml: a firmware with a relay needs a list and a pattern for its files");
    return [{ repository, files }];
  });
}
