// Leads through a set-up after the click that is its yes: the backup, the plan of the rules, the writes, and the end. The reader stays
// connected all the way, so no firmware runs in between. Only the build that can write has it.
import { Choices } from "../rules/rules.js";
import { drawNoBackup, drawNotKept } from "./backup.js";
import { drawLost } from "./connect.js";
import { remember } from "./goingon.js";
import { copy, NoBackup, store } from "./save.js";
import { drawChanged, drawCut, drawDone, drawNoPlan, drawWork } from "./working.js";
import { write } from "./writing.js";

export { drawChanged, drawCut };

/**
 * `session` is that of the backup, with the `gate` of the reader, the `images` of inkswitch, `free`, which shows a screen that the owner may leave, and `done(rows)`, which draws the menu that the reader has now.
 * `chosen` has a file for each slot, or null where the firmware stays, and what the menu calls them as `names`. `ways` lead on: `back` to the choice, `home` to the first screen, `retry` and `goOn(begun)` and `putBack(backup)` to the reader connected anew.
 */
export async function setUp(session, chosen, ways) {
  const { check, show, free, leave, rest } = session;
  session.isFree = false;
  const { drawn, tell } = drawWork(["backup", "write", "check"]);
  show(drawn);
  const lost = async () => (await leave(), show(drawLost(ways.retry)));
  const changed = async () => (await leave(), show(drawChanged(ways.retry)));

  if (!session.backup) {
    try {
      session.copied ??= await copy(session, (done, all) => tell("backup", done / all));
      session.backup = { ...session.copied, ...(await store(session, session.copied)) };
    } catch (error) {
      console.error(error); // the screen names no cause
      // The page has the bytes, so another try needs no second read.
      if (session.copied) return free(drawNotKept(error.kind, { retry: () => setUp(session, chosen, ways), leave: ways.home }));
      if (error instanceof NoBackup) return show(drawNoBackup(error.message, rest(await leave())));
      return lost();
    }
    session.backup.give();
  }
  const { backup } = session;
  tell("write", 0);
  // The yes was to what the page showed of the reader, and the plan is made from the backup.
  if (!check.is_as_seen(backup.flash)) return changed();
  let plan;
  try {
    plan = await planned(session, chosen, backup);
  } catch (why) {
    return free(drawNoPlan(String(why.message ?? why), ways.back));
  }
  const rows = plan.sets.after.filter(({ name }) => name).map(({ name, version }) => ({ name, version: version ?? "" }));
  const begun = await remember(plan.list(), backup, rows), end = await run(session, plan, tell);
  if (end.state !== "untouched") return finish(session, end, begun, ways);
  await begun.forget();
  return end.failed ? lost() : changed();
}

/** Goes on with a set-up that was cut off. The click was the yes to the same list once more. `begun` is what goingon.js found for this reader. */
export async function goOn(session, begun, ways) {
  const { show, leave } = session;
  session.isFree = false;
  const { drawn, tell } = drawWork(["backup", "write", "check"], "write");
  show(drawn);
  const end = await run(session, begun.plan, tell);
  if (end.state !== "untouched" || end.failed) return finish(session, end, begun, ways);
  // It is not as a cut in this list leaves it, so somebody used it since.
  await begun.forget();
  await leave();
  return show(drawChanged(ways.retry));
}

/** Writes what the rules ask for. The comparison of the last write is the step at the end. */
const run = ({ reader, gate }, plan, tell) =>
  write(plan.begin("yes"), { reader, gate }, {}, ({ kind, number, of, done, all }) => {
    if (!number) return;
    if (kind === "compare" && number === of) tell("check", 0);
    else tell("write", (number - 1 + (all ? done / all : 0)) / of);
  });

/** Once something is written: it is done, or the owner can go on or put the backup back. */
async function finish({ reader, show, leave, done }, { kind }, begun, ways) {
  if (kind === "done") {
    await begun.forget();
    await leave();
    done(begun.rows);
    return show(drawDone(begun.backup));
  }
  // A firmware that starts now could change what the way on or back needs, so the reader is let go without a restart.
  await reader.close().catch(() => {});
  return show(drawCut(() => ways.goOn(begun), () => ways.putBack(begun.backup)));
}

/** The plan of the rules. Throws why there is none. */
async function planned({ check, images }, { files, names }, { flash, description }) {
  const choices = new Choices(...files.map((file) => file?.copy())), wrong = choices.call(check, ...names);
  if (wrong) throw new Error(wrong);
  const [loader, menu] = await Promise.all(images.map(image));
  return check.set_up(flash, description, loader, menu, choices);
}

/** One of inkswitch's own two images, if it is the one that this page was built with. */
async function image({ file, integrity }) {
  const answer = await fetch(new URL(`../${file}`, import.meta.url), { integrity });
  if (!answer.ok) throw new Error(`the page can't load a part of inkswitch (${file})`);
  return new Uint8Array(await answer.arrayBuffer());
}
