// Leads through a restore: the two files, what they bring, the typed yes, and the writes. Only the build that can write has it.
import { given } from "../files/download.js";
import { drawEnd, drawGive, drawPlan, drawRestoring } from "./restoring.js";
import { write as writeAll } from "./writing.js";

/** `session` is that of the backup, with the `gate` of the reader. `saveFirst` begins a backup, or is null if there can be none. */
export function restore(session, saveFirst) {
  const { reader, check, gate, model, show, again, leave } = session;
  // An earlier restore may have been cut off, and nobody can see that. So only a restore that ended restarts the reader.
  const letGo = async () => (await reader.close().catch(() => {}), false);

  const give = (said) => show(drawGive(model, { take, leave: stop }, said), said === undefined);
  const stop = async () => show(drawEnd({ state: "untouched" }, await letGo(), again));

  async function take(files) {
    const { flash, description } = await given(files);
    if (!flash || !description) return give("Give both files at once, and only these two: the large one and the small one.");
    let plan;
    try {
      plan = check.restore(flash, description);
    } catch (why) {
      return give(`This backup can't go to your reader: ${why}.`);
    }
    return ask(plan, flash);
  }

  /** The plan is gone with the answer. After another word than yes nothing happened. */
  function ask(plan, flash) {
    const { date, other_model: otherModel, overview, inkswitch, doubts } = plan.restored;
    show(drawPlan({ date, otherModel, overview, inkswitch, doubts, model }, { saveFirst, leave: stop, go: (typed) => write(plan.begin(typed), flash) }));
  }

  async function write(work, flash) {
    if (!work) return give("You didn't type yes, so nothing was written. Give the files again if you want to go on.");
    const { drawn, tell } = drawRestoring();
    show(drawn);
    const end = await writeAll(work, { reader, gate }, { backup: flash }, tell);
    return show(drawEnd(end, await (end.kind === "done" ? leave() : letGo()), again));
  }

  return give();
}
