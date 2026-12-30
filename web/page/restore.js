// Leads through a restore: the two files, what they bring, the typed yes, and the writes. Only the build that can write has it.
import { given } from "../files/download.js";
import { Gate } from "../reader/gate.js";
import { md5 } from "../reader/md5.js";
import { follow } from "../reader/writer.js";
import { drawEnd, drawGive, drawPlan, drawRestoring } from "./restoring.js";

/** One for each connection. It opens after the yes, and once. */
export const closedGate = () => new Gate();

/**
 * After a cut the chip may still write its last block, and what arrives meanwhile it could lose. The time is no promise: a chip that is not
 * done by then ends in a failed connection before anything is written, and the owner starts again.
 */
export const settled = () => new Promise((done) => setTimeout(done, 1500));

/** `session` is that of the backup, with the `gate` of the reader. `saveFirst` begins a backup, or is null if there can be none. */
export function restore(session, saveFirst) {
  const { reader, check, gate, model, show, again, leave } = session;

  const give = (said) => show(drawGive(model, { take, leave: stop }, said), said === undefined);
  const stop = async () => show(drawEnd({ state: "untouched" }, await leave(), again));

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
    const { date, other_model: otherModel, overview, inkswitch, doubts } = plan;
    show(drawPlan({ date, otherModel, overview, inkswitch, doubts, model }, { saveFirst, leave: stop, go: (typed) => write(plan.begin(typed), flash) }));
  }

  async function write(work, flash) {
    if (!work) return give("You didn't type yes, so nothing was written. Give the files again if you want to go on.");
    const { drawn, tell } = drawRestoring();
    show(drawn);
    window.addEventListener("beforeunload", warn);
    let end;
    try {
      end = await follow(work, { reader, gate, sources: { backup: flash }, md5, tell });
    } finally {
      window.removeEventListener("beforeunload", warn);
    }
    // A reader that may not start is not told to: it waits in download mode for the next visit.
    const isSafe = end.kind === "done" || end.state === "untouched";
    const told = isSafe ? await leave() : (await reader.close().catch(() => {}), false);
    return show(drawEnd(end, told, again));
  }

  return give();
}

const warn = (event) => event.preventDefault();
