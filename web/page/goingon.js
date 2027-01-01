// Goes on with a set-up that was cut off: what the page keeps for that before the first write, and how it finds it again. Only the build that can write has it.
import { begun, forgetList, keepList, listOf } from "../files/begun.js";
import { kept, take } from "../files/kept.js";
import { ask } from "../reader/look.js";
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

/** The set-up that was begun on this reader and not ended, as `remember` gives it, with its `plan`. Null if there is none. `known` is one that this page still has. */
export async function find(session, known) {
  const all = known ? [known] : await stored();
  if (!all.length) return null;
  const owner = await ownerOf(session);
  for (const one of all) {
    const list = one.list ?? (await listOf(one.id)), plan = owner && session.check.go_on(list, owner);
    if (plan) return { ...one, list, plan, backup: one.backup ?? (await backupOf(one.from)) };
  }
  return null;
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
      const from = backups.find((one) => one.description === description), forget = () => forgetList(id);
      if (from) found.push({ id, rows, forget, from });
      else await forget();
    }
    return found;
  } catch (error) {
    tell(error);
    return []; // a browser that keeps nothing has nothing begun
  }
}
