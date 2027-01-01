// Keeps backups in the browser's own storage for files, where no other page sees them: a folder for each, with the flash and its description.
// The description is written last, so a folder without one is what a closed page left, and no backup.
const FLASH = "flash.bin", DESCRIPTION = "description.toml", ABOUT = "about.json";
const PLACE = "backups", LOCK = "inkswitch-backups";

/** What a browser says when there is no room, and when it refuses. */
const KINDS = { QuotaExceededError: "full", NotAllowedError: "refused", SecurityError: "refused", NoModificationAllowedError: "refused" };

/** `kind` is `full`, `refused`, `differs` or `failed`. Nothing of the backup is left then, if the browser let the page remove it. */
export class NotKept extends Error {
  constructor(kind, why) {
    super(why);
    this.kind = kind;
  }
}

/** One at a time, also with this page open twice: else one would remove what the other is writing. */
const alone = (work) => navigator.locks.request(LOCK, work);

async function place() {
  return (await navigator.storage.getDirectory()).getDirectoryHandle(PLACE, { create: true });
}

/** Asks the browser not to clear its storage when the disk fills up. A Chromium decides by itself. Another browser would put a question to the owner, so it is not asked. */
const hold = async () => "userAgentData" in navigator && navigator.storage.persist().catch(() => false);

/** Keeps a backup, each file closed and read again. `about` is what the list says of it, as plain data. Gives its id. */
export async function keep(flash, description, about) {
  await hold();
  try {
    return await alone(async () => {
      const all = await place(), id = crypto.randomUUID(), folder = await all.getDirectoryHandle(id, { create: true });
      try {
        await put(folder, FLASH, flash);
        await put(folder, ABOUT, bytesOf(JSON.stringify(about)));
        await put(folder, DESCRIPTION, bytesOf(description));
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

/** The backups with their description and what is said of them, the newest first. What a closed page left is removed. */
export async function kept() {
  return alone(async () => {
    const all = await place(), found = [];
    for (const id of await Array.fromAsync(all.keys())) {
      const folder = await all.getDirectoryHandle(id);
      if (await isThere(folder, DESCRIPTION)) found.push({ at: 0, ...(await toldOf(folder)), id, description: await textOf(folder, DESCRIPTION) });
      else await all.removeEntry(id, { recursive: true });
    }
    return found.sort((one, other) => other.at - one.at);
  });
}

/** What is said of a backup. If that can't be read, the backup still counts: its description says whether it is whole. */
const toldOf = (folder) => textOf(folder, ABOUT).then(JSON.parse).catch(() => null);

/** The bytes of the flash, and the description. */
export async function take(id) {
  const folder = await (await place()).getDirectoryHandle(id);
  return { flash: await bytesIn(folder, FLASH), description: await textOf(folder, DESCRIPTION) };
}

export const forget = (id) => alone(async () => (await place()).removeEntry(id, { recursive: true }));

async function put(folder, name, bytes) {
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
const textOf = async (folder, name) => (await fileIn(folder, name)).text();
const bytesOf = (text) => new TextEncoder().encode(text);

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
