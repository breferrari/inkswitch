// Leads through the choice: how many new firmwares, which ones, and their files. The reader is not needed for it, and nothing is written.
import { madeForAnother } from "../reader/look.js";
import { asOwn, into, isChosen, isOwn, nothing, place } from "./choice.js";
import { drawStop } from "./connect.js";
import { drawChoose, drawFiles, drawNoChoice, drawReady, titleOf } from "./firmwares.js";
import { fill } from "./releases.js";

/**
 * `session` has the `check` that passed, the `overview` of the slots, the `lists` of the releases and whether all of them are `answered`, the name of
 * the model, `show`, `again`, and `rest()` for what follows any end.
 */
export function choose(session) {
  const { check, overview, lists, model, show, rest, again } = session;
  const slots = overview.slots.map(({ holds, name, version, cannot_stay: cannotStay, sha256 }) => ({ whole: holds === "whole", name, version, cannotStay, sha256 }));
  let choice = nothing(), offers, answered;
  /** The files: one for each pick, those without a place yet, and those that are refused. */
  let got = new Map(), waiting = [], refused = [];

  function look() {
    answered = lists.wanted().length === 0;
    offers = new Map(lists.names().map((name) => {
      const newest = lists.newest(name), page = lists.page(name);
      return [name, { version: newest?.version, size: newest?.size, address: newest?.address, page, from: new URL(page).host.replace(/^www\./, ""), listed: lists.has_list(name) }];
    }));
  }

  /** GitHub is asked for what it did not give before. A list that comes late can still say that the reader is another model. */
  async function ask(draw) {
    await fill(lists);
    const other = madeForAnother(slots, lists);
    if (other) return show(drawStop(model, { stop: "other-model", reasons: [`it is the file ${other}`] }, session.told, again));
    look();
    settleAll();
    draw(false);
  }

  function which(isNew = true) {
    const goes = into(choice, slots), stays = (name) => slots.some(({ sha256 }, i) => sha256 && !goes.includes(i) && lists.is_newest(name, sha256));
    const shown = new Map([...offers].map(([name, offer]) => [name, { ...offer, stays: stays(name) }]));
    const turn = (now) => {
      choice = now;
      which(false);
    };
    show(drawChoose({ model, slots, offers: shown, answered }, choice, { turn, next: () => files(), ask: () => ask(which) }), isNew);
  }

  function files(isNew = true, busy = null) {
    if (isNew) {
      got = new Map([...got].filter(([pick]) => choice.picks.includes(pick)));
      settleAll();
    }
    const redraw = () => files(false);
    const without = (one) => (waiting = waiting.filter((other) => other !== one));
    const put = (one, pick) => {
      without(one);
      got.set(pick, Object.assign(one, { said: isOwn(pick) ? "own" : one.compare(pick) }));
      settleAll();
      redraw();
    };
    const act = {
      take,
      drop: (pick) => (got.delete(pick), redraw()),
      settle: put,
      own(one, pick) {
        const { choice: now, own } = asOwn(choice, pick);
        choice = now;
        put(one, own);
      },
      leave: (one) => (without(one), redraw()),
      back: () => which(),
      next: () => ready(),
      ask: () => ask(files),
    };
    show(drawFiles({ picks: choice.picks, offers, got, waiting, refused, answered, busy }, act), isNew);
  }

  /** Several files at once, in any order. */
  async function take(list) {
    refused = [];
    for (const file of [...list]) {
      files(false, file.name);
      const one = await read(file);
      if (one.why) refused.push(one);
      else {
        waiting = [...waiting.filter((other) => other.file !== one.file), one];
        settleAll();
      }
    }
    files(false);
  }

  /** What the rules say of a file. */
  async function read(file) {
    try {
      const seen = check.too_long(file.size) ?? check.file(new Uint8Array(await file.arrayBuffer()));
      const other = seen.sha256 && lists.for_another(seen.sha256);
      if (seen.refusal || other) return { file: file.name, why: seen.refusal ?? `it is ${other}, which was made for another model` };
      const { name, version, from_package: fromPackage, has_hash: hasHash } = seen;
      return { file: file.name, seen, name, version, fromPackage, hasHash };
    } catch (error) {
      return { file: file.name, why: `it couldn't be read (${error.message ?? error})` };
    }
  }

  /** Gives each waiting file its place, if there is one now. One that finds its place can settle where the next one goes. */
  function settleAll() {
    for (let before = -1; before !== waiting.length; ) {
      before = waiting.length;
      for (const one of waiting) {
        const known = lists.whose(one.seen);
        Object.assign(one, { whose: known?.firmware ?? null, release: known?.version ?? null, compare: (pick) => lists.compare(pick, one.seen) });
        one.says = place(choice.picks, got, one);
        const { at } = one.says;
        if (!at) continue;
        got.set(at, Object.assign(one, { said: isOwn(at) ? "own" : one.compare(at) }));
        waiting = waiting.filter((other) => other !== one);
      }
    }
  }

  function ready() {
    if (!isChosen(choice, slots)) return which();
    const goes = into(choice, slots);
    const after = slots.map((slot, i) => {
      const pick = choice.picks[goes.indexOf(i)];
      if (!pick) return { title: slot.name ?? "A firmware that doesn't say its name", text: "It stays." };
      const file = got.get(pick);
      return { title: file.release ? `${pick} ${file.release}` : isOwn(pick) ? [file.name, file.version].filter(Boolean).join(" ") || titleOf(pick, offers) : pick, text: "It is new." };
    });
    show(drawReady(after, () => files(), rest()));
  }

  look();
  if (overview.against) return show(drawNoChoice(overview.against, rest()));
  return which();
}
