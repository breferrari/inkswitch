// Keeps files in the browser's own storage, where no other page sees them: a folder for each thing, and in it its files by name.
// The last file is written last, so a folder without it is what a closed page left.
const LOCK = "inkswitch-backups";

/** What a browser says when there is no room, and when it refuses. */
const KINDS = { QuotaExceededError: "full", NotAllowedError: "refused", SecurityError: "refused", NoModificationAllowedError: "refused" };

/** `kind` is `full`, `refused`, `differs` or `failed`. Nothing of the thing is left then, if the browser let the page remove it. */
export class NotKept extends Error {
  constructor(kind, why) {
    super(why);
    this.kind = kind;
  }
}

/** One at a time, also with this page open twice: else one would remove what the other is writing. */
const alone = (work) => navigator.locks.request(LOCK, work);

const placeOf = async (place) => (await navigator.storage.getDirectory()).getDirectoryHandle(place, { create: true });

/** Asks the browser not to clear its storage when the disk fills up. A Chromium decides by itself. Another browser would put a question to the owner, so it is not asked. */
const hold = async () => "userAgentData" in navigator && navigator.storage.persist().catch(() => false);

/** Keeps a thing. `files` are pairs of a name and bytes or text, each closed and read again, in this order. Gives its id. */
export async function put(place, files) {
  await hold();
  try {
    return await alone(async () => {
      const all = await placeOf(place), id = crypto.randomUUID(), folder = await all.getDirectoryHandle(id, { create: true });
      try {
        for (const [name, what] of files) await write(folder, name, typeof what === "string" ? new TextEncoder().encode(what) : what);
        return id;
      } catch (error) {
        await all.removeEntry(id, { recursive: true }).catch(() => {});
        throw error;
      }
    });
  } catch (error) {
    throw error instanceof NotKept ? error : new NotKept(KINDS[error.name] ?? "failed", error.message);
  }
}

/** What `read(id, text)` gives for each thing that has the file `last`, where `text(name)` is a file of it. What a closed page left is removed. */
export async function each(place, last, read) {
  return alone(async () => {
    const all = await placeOf(place), found = [];
    for (const id of await Array.fromAsync(all.keys())) {
      const folder = await all.getDirectoryHandle(id);
      if (await isThere(folder, last)) found.push(await read(id, async (name) => (await fileIn(folder, name)).text()));
      else await all.removeEntry(id, { recursive: true });
    }
    return found;
  });
}

/** The bytes of a file of a thing. */
export const bytesOf = async (place, id, name) => bytesIn(await (await placeOf(place)).getDirectoryHandle(id), name);

export const remove = (place, id) => alone(async () => (await placeOf(place)).removeEntry(id, { recursive: true }));

async function write(folder, name, bytes) {
  const writing = await (await folder.getFileHandle(name, { create: true })).createWritable();
  try {
    await writing.write(bytes);
  } catch (error) {
    await writing.abort().catch(() => {});
    throw error;
  }
  await writing.close(); // Only now it is a file.
  if (!same(bytes, await bytesIn(folder, name))) throw new NotKept("differs", `${name} came back with other bytes`);
}

const fileIn = async (folder, name) => (await folder.getFileHandle(name)).getFile();
const bytesIn = async (folder, name) => new Uint8Array(await (await fileIn(folder, name)).arrayBuffer());

async function isThere(folder, name) {
  try {
    await folder.getFileHandle(name);
    return true;
  } catch (error) {
    if (error.name === "NotFoundError") return false;
    throw error;
  }
}

function same(one, other) {
  return one.length === other.length && one.every((byte, i) => byte === other[i]);
}
