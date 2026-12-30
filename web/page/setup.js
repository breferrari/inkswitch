// Leads through a set-up: the names, the list, the typed yes, and the writes. The reader stays connected from its backup to the last write, so
// no firmware runs in between. Only the build that can write has it.
import { Choices } from "../rules/rules.js";
import { drawEnd, drawList, drawNames, drawNoList, drawSetting } from "./setting.js";
import { write } from "./writing.js";

/**
 * `session` is that of the choice, with the `reader`, its `gate`, the `backup` that was just made, what is on it `now`, and the `images` of inkswitch. `files` has a file
 * for each slot, or null where the firmware stays, and `titles` what to call each slot. `back` leads to the files.
 */
export function setUp(session, { files, titles }, back) {
  const { reader, check, gate, backup, now, images, show, restart, leave, again } = session;
  const choices = () => new Choices(...files.map((file) => file?.copy()));
  let names = choices().suggested(check);

  const ask = (said) => show(drawNames(titles, names, { next: list, back, leave }, said), said === undefined);

  async function list(typed) {
    names = typed;
    const chosen = choices(), wrong = chosen.call(check, ...names);
    if (wrong) return ask(wrong);
    let plan;
    try {
      const [loader, menu] = await Promise.all(images.map(image));
      plan = check.set_up(backup.flash, backup.description, loader, menu, chosen);
    } catch (why) {
      return show(drawNoList(String(why.message ?? why), { back, leave }));
    }
    return show(drawList(now, plan.sets, backup.files, { go: (word) => begin(plan, word), back: () => ask(), leave }));
  }

  /** The plan is gone with the answer. After another word than yes nothing happened. */
  async function begin(plan, word) {
    const { goes } = plan.sets, work = plan.begin(word);
    if (!work) return ask("You didn't type yes, so nothing was written. Go on to see the list again.");
    const { drawn, tell } = drawSetting();
    show(drawn);
    const end = await write(work, { reader, gate }, {}, tell);
    // After a cut a firmware that starts could change what the restore needs. Before the first write there is nothing to go back from.
    const isOver = end.kind === "done" || end.state === "untouched";
    return show(drawEnd(end, { files: backup.files, goes }, await (isOver ? restart() : reader.close().catch(() => {})), again));
  }

  return ask();
}

/** One of inkswitch's own two images, if it is the one that this page was built with. */
async function image({ file, integrity }) {
  const answer = await fetch(new URL(`../${file}`, import.meta.url), { integrity });
  if (!answer.ok) throw new Error(`the page can't load a part of inkswitch (${file})`);
  return new Uint8Array(await answer.arrayBuffer());
}
