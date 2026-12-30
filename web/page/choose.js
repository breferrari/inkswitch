// Leads through the choice: how many new firmwares, which ones, and their files. The reader is not needed for it, and nothing is written.
import { asOwn, into, isChosen, nothing, place } from "./choice.js";
import { drawChoose, drawFiles, drawNoChoice, drawReady, fileTitle } from "./firmwares.js";
import { fill } from "./releases.js";

/**
 * `session` has the `check` that passed, the `overview` of the slots, the `lists` of the releases and whether all of them are `answered`, the name of
 * the model, `show`, `stop(found)` for a reader that turns out to be another model, and `rest()` for what follows any end. `setUp(chosen, back)` goes on
 * from the files, in a build that can.
 */
export function choose(session) {
  const { check, overview, lists, model, show, rest, stop, setUp } = session;
  const slots = overview.slots.map(({ holds, name, version, cannot_stay: cannotStay, sha256 }) => ({ whole: holds === "whole", name, version, cannotStay, sha256 }));
  /** `offers` has each version of each firmware, by the name that a pick has here. */
  let choice = nothing(), offers, answered;
  /** The files: one for each pick, those without a place yet, and those that are refused. */
  let got = new Map(), waiting = [], refused = [];

  function look() {
    answered = lists.wanted().length === 0;
    offers = new Map(lists.offers().map((offer) => {
      const { firmware, under, which, version, size, address } = offer, page = lists.page(firmware);
      const stays = (goes) => slots.some(({ sha256 }, i) => sha256 && !goes.includes(i) && offer.is(sha256));
      return [`${firmware} ${which}`, { firmware, under, which, version, size, address, page, from: new URL(page).host.replace(/^www\./, ""), listed: lists.has_list(firmware), stays }];
    }));
  }

  /** GitHub is asked for what it did not give before. A list that comes late can still say that the reader is another model. */
  async function ask(draw) {
    await fill(lists);
    check.compare(lists);
    const found = check.found();
    if (found.stop) return stop(found);
    look();
    settleAll();
    draw(false);
  }

  function which(isNew = true) {
    const goes = into(choice, slots), shown = new Map([...offers].map(([pick, offer]) => [pick, { ...offer, stays: offer.stays(goes) }]));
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
      got.set(pick, one);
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

  /** The pick for what a checksum said, whether it can be chosen here or not. Only a project without a list gives no version, and it has one. */
  function pickOf({ firmware, version }) {
    const found = [...offers].find(([, offer]) => offer.firmware === firmware && (!version || offer.version === version));
    return found?.[0] ?? `${firmware} ${version}`;
  }

  /** Gives each waiting file its place, if there is one now. One that finds its place can settle where the next one goes. */
  function settleAll() {
    for (let before = -1; before !== waiting.length; ) {
      before = waiting.length;
      for (const one of waiting) {
        const known = lists.whose(one.seen);
        Object.assign(one, { whose: known?.firmware ?? null, release: known?.version ?? null, compare: (pick) => lists.compare(offers.get(pick).firmware, one.seen), isAnother: (pick) => lists.is_another(offers.get(pick).firmware, one.seen) });
        one.says = place(choice.picks, got, { ...one, whose: known && pickOf(known), isVersionOf: (pick) => offers.get(pick).firmware === known.firmware });
        const { at } = one.says;
        if (!at) continue;
        const before = got.get(at);
        if (before && before.file !== one.file) refused.push({ file: before.file, why: `it gave its place to ${one.file}, which is ${fileTitle(at, offers, one)}` });
        got.set(at, one);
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
      return { title: fileTitle(pick, offers, got.get(pick)), text: "It is new." };
    });
    if (!setUp) return show(drawReady(after, () => files(), rest()));
    const chosen = slots.map((_, i) => got.get(choice.picks[goes.indexOf(i)])?.seen);
    return setUp({ files: chosen, titles: after.map(({ title }) => title) }, () => files());
  }

  look();
  if (overview.against) return show(drawNoChoice(overview.against, rest()));
  return which();
}
