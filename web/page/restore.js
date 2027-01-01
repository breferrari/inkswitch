// Leads through a restore: which backup, what it brings, the yes, and the writes. Only the build that can write has it.
import { download, given } from "../files/download.js";
import { kept, take as takeKept } from "../files/kept.js";
import { ask } from "../reader/look.js";
import { drawDescription } from "./backup.js";
import { rest } from "./connect.js";
import { drawEnd, drawGive, drawPlan, drawRestoring } from "./restoring.js";
import { describe, NoBackup } from "./save.js";
import { write as writeAll } from "./writing.js";

/** `session` is that of the backup, with the `gate` of the reader. `saveFirst` begins a backup, or is null if there can be none. `back` leads to where the owner came from. `known` is the backup of a set-up that was cut off: the owner picked it already, with a click that is the yes. */
export function restore(session, saveFirst, back, known = null) {
  const { reader, check, gate, model, show, again, leave } = session;
  // An earlier restore may have been cut off, and nobody can see that. So only a restore that ended restarts the reader.
  const letGo = async () => (await reader.close().catch(() => {}), false);
  const stop = async () => show(drawEnd({ state: "untouched" }, await letGo(), again));

  let owner; // whose the reader is, once it was asked
  /** Whether each of these is from another reader. One of which that can't be told is refused before the first write, if it is. */
  async function sorted(all) {
    if (all.length && !owner) {
      owner = check.owner();
      if (owner) await ask(reader, owner).catch(() => {}); // a reader that is gone hides none of them
    }
    return all.map((one) => ({ ...one, isOther: owner?.is_another(one.description) === true }));
  }

  async function give(said) {
    const all = await sorted(await kept().catch(() => [])); // a browser that keeps none still takes a file
    show(drawGive(model, all, { pick: async (id) => look(await takeKept(id).catch(() => ({}))), take, back }, said), said === undefined);
  }

  async function take(files) {
    let two;
    try {
      two = await given(files);
    } catch (why) {
      return give(`This backup can't go to your reader: ${why.message}.`);
    }
    return two.flash && !two.description && files.length === 1 ? alone(two.name, two.flash) : look(two);
  }

  function look({ flash, description }) {
    if (!flash || !description) return give("That is not a backup. Give the file that the page saved, or both files of an older one.");
    let plan;
    try {
      plan = check.restore(flash, description);
    } catch (why) {
      return give(`This backup can't go to your reader: ${why}.`);
    }
    return known ? write(plan.begin("yes"), flash) : offer(plan, flash);
  }

  /** A flash without its description: it is made again if the reader still has exactly that. */
  async function alone(name, flash) {
    try {
      const description = await describe(session, flash);
      return show(drawDescription(`${name}.toml`, () => download(`${name}.toml`, [description]), rest(await leave(), again)));
    } catch (error) {
      return give(error instanceof NoBackup ? `That file is without its description, and it is not what is on your reader: ${error.message}.` : `The page can't compare that file: ${error.message}.`);
    }
  }

  /** The plan is gone with the click, which is the yes to it. */
  function offer(plan, flash) {
    const { date, other_model: otherModel, overview, inkswitch, doubts } = plan.restored;
    show(drawPlan({ date, otherModel, overview, inkswitch, doubts, model }, { saveFirst, leave: stop, go: () => write(plan.begin("yes"), flash) }));
  }

  async function write(work, flash) {
    const { drawn, tell } = drawRestoring();
    show(drawn);
    const end = await writeAll(work, { reader, gate }, { backup: flash }, tell);
    if (end.kind === "done") await session.begun?.forget();
    return show(drawEnd(end, await (end.kind === "done" ? leave() : letGo()), again));
  }

  return known ? look(known) : give();
}
