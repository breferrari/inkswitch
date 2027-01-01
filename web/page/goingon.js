// Goes on with a set-up that was cut off: what the page keeps for that before the first write, and how it finds it again. Only the build that can write has it.
import { begun, forgetList, keepList, listOf } from "../files/begun.js";
import { kept, take } from "../files/kept.js";
import { ask } from "../reader/look.js";
import { md5 } from "../reader/md5.js";
import { follow } from "../reader/writer.js";
import { handed } from "./save.js";

/**
 * Keeps the list of a set-up. `backup` is the one from before it, and `rows` what the menu has in the end. Gives all that a later run needs, with `forget()` for once
 * it is done or undone. If the browser keeps nothing, this page alone can go on, and the backup is there for any other.
 */
export async function remember(list, backup, rows) {
  const id = await keepList(list, { description: backup.description, rows }).catch(tell);
  return { list, backup, rows, forget: async () => id && forgetList(id).catch(tell) };
}

/** No screen says it, because the set-up itself goes on. */
function tell(error) {
  console.error(error);
}

/** Whose the connected reader is. Nothing if it does not say. */
async function ownerOf({ reader, check }) {
  const owner = check.owner();
  if (owner) await ask(reader, owner);
  return owner;
}

/**
 * The set-up that was cut off on this reader, as `remember` gives it, with its `plan`. Null if there is none. `known` is one that this page still has, and `isSure` leaves out the look at how far it came.
 * A list goes if the reader is as before it, because the page was closed or somebody put the backup back, or if the reader was used since.
 */
export async function find(session, known, isSure) {
  const all = known ? [known] : await stored();
  if (!all.length) return null;
  const owner = await ownerOf(session);
  for (const one of all) {
    const list = one.list ?? (await listOf(one.id)), planned = () => owner && session.check.go_on(list, owner), plan = planned();
    if (!plan) continue;
    if (isSure || (await isCut(session, plan, Boolean(known)))) return { ...one, list, plan: isSure ? plan : planned(), backup: one.backup ?? (await backupOf(one.from)) };
    await one.forget();
  }
  return null;
}

/** Whether the reader is as a cut leaves it, or has all of the list and this page has yet to say so. */
async function isCut({ reader, gate }, plan, isOurs) {
  const { kind, state, failed } = await follow(plan.look(), { reader, gate, sources: {}, md5, tell() {} });
  if (failed) throw failed;
  return state === "cut" || (kind === "done" && isOurs);
}

async function backupOf({ id, name }) {
  const { flash, description } = await take(id);
  return { flash, description, ...handed(name, flash, description) };
}

/** Those of an earlier page. One whose backup was deleted goes too. */
async function stored() {
  try {
    const [lists, backups] = [await begun(), await kept()], found = [];
    for (const { id, description, rows } of lists) {
      const from = backups.find((one) => one.description === description), forget = () => forgetList(id).catch(tell);
      if (from) found.push({ id, rows, forget, from });
      else await forget();
    }
    return found;
  } catch (error) {
    tell(error);
    return []; // a browser that keeps nothing has nothing begun
  }
}
