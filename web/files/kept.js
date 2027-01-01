// The backups that the browser keeps, each with its flash and its description. Without the description there is no backup.
import { begun, forgetList } from "./begun.js";
import { bytesOf, each, put, remove } from "./storage.js";

const FLASH = "flash.bin", DESCRIPTION = "description.toml", ABOUT = "about.json";
const PLACE = "backups";

/** Keeps a backup. `about` is what the list says of it, as plain data. Gives its id, or throws a `NotKept`. */
export const keep = (flash, description, about) => put(PLACE, [[FLASH, flash], [ABOUT, JSON.stringify(about)], [DESCRIPTION, description]]);

/** The backups with their description and what is said of them, the newest first. */
export async function kept() {
  const found = await each(PLACE, DESCRIPTION, async (id, text) => ({ at: 0, ...(await toldOf(text)), id, description: await text(DESCRIPTION) }));
  return found.sort((one, other) => other.at - one.at);
}

/** What is said of a backup. If that can't be read, the backup still counts: its description says whether it is whole. */
const toldOf = (text) => text(ABOUT).then(JSON.parse).catch(() => null);

/** The bytes of the flash, and the description. */
export async function take(id) {
  return { flash: await bytesOf(PLACE, id, FLASH), description: new TextDecoder().decode(await bytesOf(PLACE, id, DESCRIPTION)) };
}

/** Removes a backup, and with it the list of a set-up that was begun from it: nothing could be undone by it any more. */
export async function forget(id) {
  const one = (await kept()).find((backup) => backup.id === id);
  await remove(PLACE, id);
  for (const list of await begun()) if (list.description === one?.description) await forgetList(list.id);
}
