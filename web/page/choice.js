// What the owner wants in the slots, and which file goes to which firmware. It draws nothing and knows no reader. What a file is, and whether
// it is the one of a project, the rules have said before.

/** Files of the owner's own. No firmware can have such a name: the rules allow no space at its start. */
export const OWN = [" own 1", " own 2"];
export const isOwn = (pick) => OWN.includes(pick);

/** Nothing is chosen yet: how many new firmwares, the slot whose firmware goes where both have one, and what comes. */
export const nothing = () => ({ count: null, out: null, picks: [] });

/** Another number, or another slot, begins the picks anew: what may be picked depends on both. */
export const withCount = (_, count) => ({ ...nothing(), count });
export const withOut = (choice, out) => ({ ...choice, out, picks: [] });

/** Picks a firmware, or puts it back. With one to pick, another one takes its place. */
export function withPick(choice, pick) {
  const { count, picks } = choice;
  if (picks.includes(pick)) return { ...choice, picks: picks.filter((one) => one !== pick) };
  if (count === 1) return { ...choice, picks: [pick] };
  return picks.length < count ? { ...choice, picks: [...picks, pick] } : choice;
}

/** Picks a firmware by its card, or puts it back. `all` are the versions of it that can be taken, and the first one is picked. */
export function withCard(choice, all) {
  const others = choice.picks.filter((pick) => !all.includes(pick));
  return others.length < choice.picks.length ? { ...choice, picks: others } : withPick(choice, all[0]);
}

/** Takes another version of a firmware that is picked. Where both picks are versions of it, a press puts that one back. */
export function withVersion(choice, all, pick) {
  const mine = choice.picks.filter((one) => all.includes(one));
  if (mine.length > 1) return { ...choice, picks: choice.picks.filter((one) => one !== pick) };
  return { ...choice, picks: choice.picks.map((one) => (one === mine[0] ? pick : one)) };
}

/** Takes one more version of a firmware that is picked, beside the first. */
export const withSecond = (choice, all) => withPick(choice, all.find((pick) => !choice.picks.includes(pick)));

/** What the slots allow. `slots` say whether they are `whole`, and why they cannot stay. */
export function allowed(slots) {
  const stays = (slot) => slot.whole && !slot.cannotStay;
  return { both: slots.every((slot) => slot.whole), one: slots.some(stays), out: slots.map((_, i) => slots.some((slot, other) => other !== i && stays(slot))) };
}

/** The slots that get a new firmware, in the order of the picks. */
export function into({ count, out }, slots) {
  if (count === 2) return [0, 1];
  if (count !== 1) return [];
  if (!allowed(slots).both) return [slots.findIndex((slot) => !slot.whole)];
  return out === null ? [] : [out];
}

/** The slots whose firmware stays. */
export const staying = (choice, slots) => slots.map((_, i) => i).filter((i) => slots[i].whole && into(choice, slots).length && !into(choice, slots).includes(i));

export const isChosen = (choice, slots) => into(choice, slots).length > 0 && choice.picks.length === choice.count;

/**
 * Where a file goes. `got` has the picks that have one. `file.whose` is the version of a firmware that its checksum names, `file.isVersionOf(pick)` whether that is another version of this pick, `file.name` what it calls itself, and
 * `file.compare(pick)` what the project's list says of it, and `file.isAnother(pick)` whether it calls itself another known firmware. Gives `at`, the pick; or `ask`, the picks it may be; or `why`, with the picks that it could
 * be a file of the owner's own for, `instead`.
 */
export function place(picks, got, file) {
  const open = picks.filter((pick) => !got.has(pick)), own = open.filter(isOwn), named = open.filter((pick) => !isOwn(pick));
  if (file.whose) {
    if (picks.includes(file.whose)) return { at: file.whose }; // also over an earlier one: it is surely this firmware
    return own.length ? { at: own[0] } : { why: "not-chosen", instead: named.filter(file.isVersionOf) };
  }
  const said = new Map(named.map((pick) => [pick, file.compare(pick)]));
  const free = named.filter((pick) => said.get(pick) === "no-list"), can = [...free.filter((pick) => !file.isAnother(pick)), ...own];
  const calls = can.filter((pick) => pick === file.name);
  if (can.length > 1 && own.length < can.length) return calls.length === 1 && !own.length ? { at: calls[0] } : { ask: can };
  if (can.length) return { at: can[0] };
  if (!open.length) return { why: "enough", instead: [] };
  const why = named.some((pick) => said.get(pick) === "no-answer") ? "no-answer" : free.length ? "calls-itself" : "another";
  return { why, instead: why === "calls-itself" ? free : open };
}

/** The same choice, with a file of the owner's own in the place of a firmware. */
export function asOwn(choice, pick) {
  const own = OWN.find((one) => !choice.picks.includes(one));
  return { choice: { ...choice, picks: choice.picks.map((one) => (one === pick ? own : one)) }, own };
}
