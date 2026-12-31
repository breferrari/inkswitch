// Decides what the relay passes on. It asks nobody and fetches nothing. The projects come from outside, as data.

// The one page that may ask.
export const PAGE = "https://inkswitch.brennoferrari.com";
// As much as the whole flash of a reader. No firmware is larger.
export const MOST = 16 * 1024 * 1024; // bytes
// Where GitHub sends whoever asks for a file of a release.
const STORE = "https://release-assets.githubusercontent.com";

/**
 * The address at GitHub for `/<owner>/<repository>/<release>/<file>`, or null if that is no file of a listed project.
 * "%2B" for "+" is the only escape it takes, so an encoded slash or dot is refused and not read.
 */
export function address(path, listed) {
  const parts = path.split("/");
  if (parts.length !== 5 || parts[0] !== "") return null;
  const [owner, name, release, file] = parts.slice(1).map((part) => part.replaceAll("%2B", "+"));
  const project = listed.find(({ repository }) => repository === `${owner}/${name}`);
  if (!project || !plain(release) || !plain(file) || !project.files.some((pattern) => fits(pattern, file))) return null;
  return `https://github.com/${project.repository}/releases/download/${escaped(release)}/${escaped(file)}`;
}

/** Whether GitHub sent us to its own store of release files. The slash ends the name of the host. */
export const stored = (location) => Boolean(location?.startsWith(`${STORE}/`));

/** Whether the length that GitHub gives is there and is not too much. */
export const small = (length) => /^[1-9]\d{0,9}$/.test(length ?? "") && Number(length) <= MOST;

const plain = (text) => /^[A-Za-z0-9_+-][A-Za-z0-9._+-]*$/.test(text);
const escaped = (text) => text.replaceAll("+", "%2B");

/** Whether a name fits a pattern, where `*` stands for anything. As `fits` in installer/core/src/releases.rs. */
function fits(pattern, name) {
  const [first, ...rest] = pattern.split("*");
  if (!rest.length) return name === pattern;
  if (!name.startsWith(first)) return false;
  const last = rest.pop();
  let at = first.length;
  for (const part of rest) {
    const found = name.indexOf(part, at);
    if (found < 0) return false;
    at = found + part.length;
  }
  return name.length - at >= last.length && name.endsWith(last);
}
