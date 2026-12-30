// Puts a backup into a folder that the owner picked, and reads it again from there. It asks the folder for its own names only.

/** What a browser says when a disk is full, and when it or the owner refuses. */
const KINDS = { QuotaExceededError: "full", NotAllowedError: "refused", SecurityError: "refused", NoModificationAllowedError: "refused" };

/** `kind` is `full`, `refused`, `differs` or `failed`, and `left` names what this run put there. None of it is a backup. */
export class NotSaved extends Error {
  constructor(kind, left, why) {
    super(why);
    Object.assign(this, { kind, left });
  }
}

export const canPick = () => typeof window.showDirectoryPicker === "function";

/** Needs a click. Gives null if the owner closed the window. */
export async function pickFolder() {
  try {
    return await window.showDirectoryPicker({ mode: "readwrite" });
  } catch (error) {
    if (error.name === "AbortError") return null;
    throw new NotSaved(KINDS[error.name] ?? "failed", [], error.message);
  }
}

/** Writes the flash and its description, each closed and read again. Gives their names, which nothing had before. */
export async function saveInto(folder, base, flash, description) {
  const left = [];
  try {
    const name = await free(folder, base);
    for (const [file, bytes] of [[name, flash], [`${name}.toml`, new TextEncoder().encode(description)]]) {
      const handle = await folder.getFileHandle(file, { create: true });
      left.push(file);
      const writing = await handle.createWritable();
      await writing.write(bytes);
      await writing.close(); // Only now it is a file. Until then the bytes lie elsewhere.
      if (!same(bytes, new Uint8Array(await (await handle.getFile()).arrayBuffer()))) throw new NotSaved("differs", left, `${file} came back with other bytes`);
    }
    return left;
  } catch (error) {
    if (error instanceof NotSaved) throw error;
    throw new NotSaved(KINDS[error.name] ?? "failed", left, error.message);
  }
}

/** The first name that neither the flash nor its description would take from another file. */
async function free(folder, base) {
  for (let number = 1; ; number++) {
    const name = `${base}${number === 1 ? "" : `-${number}`}.bin`;
    if (!(await isThere(folder, name)) && !(await isThere(folder, `${name}.toml`))) return name;
  }
}

async function isThere(folder, name) {
  try {
    await folder.getFileHandle(name);
    return true;
  } catch (error) {
    if (error.name === "NotFoundError") return false;
    if (error.name === "TypeMismatchError") return true; // a folder has the name
    throw error;
  }
}

function same(one, other) {
  return one.length === other.length && one.every((byte, i) => byte === other[i]);
}
