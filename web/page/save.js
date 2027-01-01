// Makes a backup without a question: the read, the comparison with the chip, the copy that the browser keeps, and the download.
import { packed } from "../files/archive.js";
import { download } from "../files/download.js";
import { keep } from "../files/kept.js";
import { ask } from "../reader/look.js";
import { drawNoBackup, drawNotKept, drawSaved, drawSaving } from "./backup.js";
import { drawLost, drawStopped } from "./connect.js";

const today = () => new Date().toISOString().slice(0, 10); // in UTC, as the command line has it

/**
 * A page that hands out a backup and goes no further.
 * `session` has the reader, what was `seen` of its flash, the `check` that passed, the name of the model, the name and version of the library as `tool`, `show`, what is on the reader as `holds`,
 * `stays`, whether the reader stays connected once the backup is made, `rest(told)` for what follows any end, `onward(told, backup)` for what follows a backup, `again`, `retry`, and `leave()`, which restarts the reader, lets go of it and says whether it was told.
 */
export async function save(session) {
  const { stays, show, rest, onward, again, leave } = session;
  const { drawn, progress } = drawSaving();
  let copied, told = null; // whether the reader took its restart. Until it was asked to, it is connected
  show(drawn);
  try {
    copied = await copy(session, progress);
  } catch (error) {
    console.error(error); // the screen names no cause
    told = await leave();
    return show(error instanceof NoBackup ? drawNoBackup(error.message, rest(told)) : drawLost(session.retry));
  }
  if (!stays) told = await leave();
  return keepIt();

  /** The page has the bytes, so another try needs no second read. */
  async function keepIt() {
    let kept;
    try {
      kept = await store(session, copied);
    } catch ({ kind }) {
      return show(drawNotKept(kind, { retry: keepIt, leave: async () => show(drawStopped(told ?? (await leave()), again)) }));
    }
    kept.give();
    return show(drawSaved(kept, stays, onward(told, told === null ? { ...copied, ...kept } : null)));
  }
}

/** Reads what the page has not seen of the flash, and compares all of it with the chip. Gives it with its description. */
export async function copy({ reader, check, tool, seen }, progress) {
  const backup = await begun(reader, check, tool);
  for (;;) {
    const isNew = seen.isEmpty, flash = await seen.whole(reader, backup.size, progress);
    seen.forget(); // what is not right is read anew, and what is right is in the backup
    try {
      return { flash, description: described(backup, flash, await reader.md5(backup.size)) };
    } catch (error) {
      if (isNew || !(error instanceof NoBackup)) throw error;
    }
  }
}

/** Keeps a copy in the browser. Gives the name of the archive, and `give`, which hands it out. */
export async function store({ model, holds, stays, suffix = "" }, { flash, description }) {
  const base = `${model.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-${today()}${suffix}`;
  if (stays) await keep(flash, description, { at: Date.now(), holds, name: base }); // without a restore nobody could take or delete it
  return handed(base, flash, description);
}

/** A backup as the owner gets it: the name of its archive, and `give`, which hands it out. */
export function handed(base, flash, description) {
  const { name, parts } = packed(base, flash, description);
  return { name, give: () => download(name, parts) };
}

/** The description of a flash file, if the reader has the same. Throws a `NoBackup` if not. */
export async function describe({ reader, check, tool }, flash) {
  const backup = await begun(reader, check, tool);
  return described(backup, flash, await reader.md5(backup.size));
}

export class NoBackup extends Error {}

/** The rules' object, with the reader's address. */
async function begun(reader, check, tool) {
  const backup = check.backup(tool, today());
  if (!backup) throw new NoBackup("the page doesn't know enough about this reader");
  await ask(reader, backup);
  return backup;
}

function described(backup, flash, md5) {
  try {
    return backup.description(flash, md5);
  } catch (why) {
    throw new NoBackup(String(why));
  }
}
