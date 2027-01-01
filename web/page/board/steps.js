// Leads the owner on the screen that shows the reader and what it gets: it asks GitHub again, looks at the files with the rules, and draws anew after each change.
import { name_fault as faultOf, names as suggest } from "../../rules/rules.js";
import { fill } from "../releases.js";
import { drawBoard, nameOf } from "./draw.js";
import { OWN, Wanted } from "./state.js";

/**
 * `session` has the `check` that passed, its `overview`, the `lists` of the releases, the `model`, the `drawn` reader, `show`, `stop(found)` for a reader that turns out to be another model, `cancel` and `restore`, which is null if there is none.
 * `go(chosen)` hears what the owner wants. Gives what draws the screen, also when the owner comes back to it.
 */
export function board({ check, overview, lists, model, drawn, show, stop, cancel, restore, go }) {
  const wanted = new Wanted(overview.slots.map(plain));
  let offers, open = null, versions = null, refused = null, isWhole = false;

  const look = () => (offers = new Map(lists.offers().map((offer) => [`${offer.firmware} ${offer.which}`, described(offer, lists.page(offer.firmware))])));

  /** What the menu calls the firmware in each slot. The owner's own word goes before that of the rules. */
  function names() {
    const { filled } = wanted, their = wanted.slots.map((_, i) => offers.get(wanted.at(i).pick)?.version ?? "");
    const calls = wanted.slots.map((_, i) => wanted.at(i).name || (wanted.at(i).pick ? nameOf(wanted.at(i).pick, offers) : ""));
    const said = suggest(check, calls, their);
    // One that says no name is called as its box calls it, and the rules tell it from another one of that name.
    const all = filled.every((i) => said[i]) ? said : suggest(check, calls.map((name, i) => name || (filled.includes(i) && !said[i] ? nameOf(OWN) : "")), their);
    return wanted.slots.map((_, i) => (filled.includes(i) ? wanted.at(i).name || all[i] : ""));
  }

  function draw(isNew = true) {
    drawSteps(isNew);
    const all = names(), rows = wanted.filled.map((i) => ({ i, name: all[i], version: (wanted.at(i).pick ? offers.get(wanted.at(i).pick)?.version : wanted.slots[i].version) ?? "" }));
    drawn.names(model.shape, rows, { fault: () => faultOf(...names()), rename });
  }

  function rename(i, name) {
    wanted.rename(i, name.trim());
    drawSteps(false);
    return names()[i];
  }

  function drawSteps(isNew) {
    const view = { wanted, offers, answered: !lists.wanted().length, model: model.name, open, versions, refused, fault: faultOf(...names()), names: names(), isWhole, hasMenu: check.found().inkswitch === "whole", isMarked: check.marks_slots(...wanted.slots.map((_, i) => wanted.at(i).file?.seen?.copy())) };
    show(drawBoard(view, act), isNew);
  }

  const turn = (change, focus) => (...given) => {
    refused = null;
    change(...given);
    draw(false);
    if (focus && document.activeElement === document.body) document.getElementById(focus(...given))?.focus();
  };
  const act = {
    open: turn((i) => ([open, versions] = [i, null])),
    versions: turn((i) => ([open, versions] = [null, i]), (i) => `open-${i}`),
    pick: turn((i, pick) => (wanted.pick(i, pick), ([open, versions] = [null, null])), (i) => `open-${i}`),
    undo: turn((i) => (wanted.undo(i), ([open, versions] = [null, null])), (i) => `open-${i}`),
    anyway: () => turn(({ at, file }) => wanted.giveAsOwn(at, file), () => `open-${open ?? 0}`)(refused),
    take,
    ask,
    whole: (isOpen) => (isWhole = isOpen),
    cancel,
    restore,
    go: () => go({ files: wanted.slots.map((_, i) => wanted.at(i).file?.seen ?? null), names: names() }),
  };

  /** A list that comes late can still say that the reader is another model. */
  async function ask() {
    await fill(lists);
    check.compare(lists);
    const found = check.found();
    if (found.stop) return stop(found);
    look();
    draw(false);
  }

  async function take(i, file) {
    const { pick } = wanted.at(i), { fault, ...given } = await read(file);
    if (wanted.at(i).pick !== pick) return; // the owner changed it meanwhile
    refused = fault ? { at: i, fault } : pick === OWN || isIt(offers.get(pick), given) ? null : { at: i, fault: "other", file: given };
    if (!refused) wanted.give(i, given);
    draw(false);
    if (document.activeElement === document.body) document.getElementById(refused ? `file-${i}` : `open-${i}`)?.focus();
  }

  /** What the rules say of a file. */
  async function read(file) {
    try {
      const seen = check.too_long(file.size) ?? check.file(new Uint8Array(await file.arrayBuffer()));
      if (seen.refusal) return { fault: seen.fault };
      return lists.for_another(seen.sha256) ? { fault: "model" } : { seen, ignoresMark: seen.ignores_mark, isKnown: Boolean(lists.whose(seen)), isUntried: seen.is_untried };
    } catch {
      return { fault: "damaged" }; // the browser could not read it
    }
  }

  /** Whether the file is the version that was picked. Without a list there is only what it calls itself. */
  function isIt({ firmware, version }, { seen }) {
    const whose = lists.whose(seen);
    if (whose) return whose.firmware === firmware && (!version || !whose.version || whose.version === version);
    return lists.compare(firmware, seen) === "no-list" && !lists.is_another(firmware, seen);
  }

  look();
  return draw;
}

/** The rules give objects that lie in their own memory, and a new one at each look. */
const plain = ({ holds, name, version, against_staying: against, is_left: isLeft, ignores_mark: ignoresMark }) => ({ whole: holds === "whole", damaged: holds === "damaged", name, version, against, isLeft, ignoresMark });
const described = ({ firmware, under, about, which, version, address, is_untried: isUntried }, page) => ({ firmware, under, about, which, version, address, isUntried, page, from: new URL(page).host.replace(/^www\./, "") });
