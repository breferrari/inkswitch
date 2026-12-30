// Leads through the backup: where to, the read, the comparison with the chip, and the files. The bytes of the reader are held by one
// object, for as long as this step lasts.
import { Backup } from "../rules/rules.js";
import { download, given } from "../files/download.js";
import { canPick, pickFolder, saveInto } from "../files/folder.js";
import { ask } from "../reader/look.js";
import { drawComparing, drawDescription, drawDownloads, drawLeft, drawNoBackup, drawNotSaved, drawReading, drawSaved, drawWhere, drawWriting } from "./backup.js";
import { drawLost, drawStopped } from "./connect.js";

/**
 * `session` has the reader, the `check` that passed, the name of the model, the name and version of the library as `tool`, `show`,
 * `stays`, whether the reader stays connected once the backup is made, `rest(told)` for what follows any end, `onward(told, backup)` for what follows a backup, `again`, and `leave()`, which restarts the reader, lets go of it and says whether it was told.
 */
export function save(session) {
  const { reader, check, model, tool, stays, suffix = "", show, rest, onward, again, leave } = session;
  const day = new Date().toISOString().slice(0, 10); // in UTC, as the command line has it
  const held = { flash: null, description: null, folder: null, name: `${model.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-${day}${suffix}` };
  /** What tries left in folders, by place, and what was handed out as downloads: each with what takes its bytes back from the browser. */
  const left = [], handed = [];
  let told = null; // whether the reader took its restart. Until it was asked to, it is connected

  const drop = () => {
    Object.assign(held, { flash: null, description: null, folder: null });
    for (const { release } of handed) release();
  };
  /** Any end. The bytes go, and then it is drawn. */
  const end = (drawn) => {
    drop();
    show(drawn);
  };
  const refuse = async () => end(drawStopped(await leave(), again));

  async function where(wrong) {
    show(drawWhere({ pick: canPick() ? pick : null, download: () => read(offer), lost, leave: refuse, stays }, wrong));
  }

  async function pick() {
    try {
      held.folder = await pickFolder();
    } catch (error) {
      return where(error.kind);
    }
    return held.folder ? read(put) : where("closed");
  }

  /** All of the flash, and the description if the chip has the same. Then the reader is free. `next` is what becomes of the bytes. */
  async function read(next) {
    let stopped = false;
    const drawing = drawReading(() => (stopped = true));
    show(drawing.drawn);
    let failed = null;
    try {
      const backup = await begun();
      held.flash = await reader.read(backup.size, (done, all) => {
        if (stopped) throw new Error("stopped");
        drawing.progress(done, all);
      });
      drawing.checking();
      held.description = described(backup, held.flash, await reader.md5(backup.size));
    } catch (error) {
      failed = error;
    }
    if (!stays || stopped || failed) told = await leave();
    if (stopped) return end(drawStopped(told, again));
    if (failed) return end(failed instanceof NoBackup ? drawNoBackup(failed.message, rest(told)) : drawLost(failed.message, told, again));
    return next();
  }

  /** The rules' object, with the reader's address. */
  async function begun() {
    const backup = check.backup(tool, day);
    if (!backup) throw new NoBackup("the page doesn't know enough about this reader");
    await ask(reader, backup);
    return backup;
  }

  async function put() {
    show(drawWriting());
    const { folder } = held;
    try {
      const files = await saveInto(folder, held.name, held.flash, held.description);
      saved(files, folder.name, { left });
    } catch (error) {
      notSaved(error);
    }
  }

  /** What follows needs the bytes only if the reader is still connected. */
  function saved(files, where, more) {
    const { flash, description } = held;
    end(drawSaved(files, where, onward(told, told === null ? { flash, description, files } : null), more));
  }

  /** Ends it after the read. What this run left on the computer is named once more. */
  async function stop() {
    told ??= await leave();
    const downloads = handed.length ? [{ where: "your downloads folder, or where your browser puts downloads", files: [...new Set(handed.map(({ file }) => file))] }] : [];
    const [title, nothing, ...after] = drawStopped(told, again);
    end([title, nothing, ...drawLeft([...left, ...downloads]), ...after]);
  }

  function notSaved(error) {
    if (error.left?.length) left.push({ where: `the folder ${held.folder.name}`, files: error.left });
    show(drawNotSaved(error, left, { pick: another, download: () => offer(), leave: stop }));
  }

  async function another() {
    try {
      const folder = await pickFolder();
      if (!folder) return notSaved({ kind: "closed" });
      held.folder = folder;
    } catch (error) {
      return notSaved(error);
    }
    return put();
  }

  function offer(said) {
    const files = [`${held.name}.bin`, `${held.name}.bin.toml`];
    const give = (i) => handed.push({ file: files[i], release: download(files[i], [held.flash, held.description][i]) });
    show(drawDownloads(files, give, back, stop, said), said === undefined);
  }

  async function back(files) {
    const { flash, description } = await given(files);
    if (!flash || !description) return offer("Give both files at once, and only these two: the large one and the small one.");
    try {
      Backup.whole(flash, description);
    } catch (why) {
      return offer(`These two are not the backup that the page made: ${why}. Give the two newest files, or download both again.`);
    }
    if (description !== held.description) return offer("That is another backup, and a whole one. The one that the page just made isn't back yet.");
    const [large, small] = [...files].sort((one, other) => other.size - one.size).map((file) => file.name);
    return saved([large, small], null, { left, rename: small === `${large}.toml` ? null : `${large}.toml` });
  }

  /** The small file of a backup again, if the reader still has what is in the large one. */
  async function lost([file]) {
    show(drawComparing());
    let drawn;
    try {
      const flash = new Uint8Array(await file.arrayBuffer()), backup = await begun();
      const description = described(backup, flash, await reader.md5(backup.size));
      drawn = (after) => drawDescription(`${file.name}.toml`, () => download(`${file.name}.toml`, description), after);
    } catch (error) {
      drawn = (after) => (error instanceof NoBackup ? drawNoBackup(error.message, after) : drawLost(error.message, told, again));
    }
    told = await leave();
    end(drawn(rest(told)));
  }

  return where();
}

class NoBackup extends Error {}

function described(backup, flash, md5) {
  try {
    return backup.description(flash, md5);
  } catch (why) {
    throw new NoBackup(String(why));
  }
}
