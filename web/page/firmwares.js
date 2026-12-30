// Draws the step in which the owner chooses the firmwares, and the one that takes their files.
import { element } from "./element.js";
import { sentence } from "./sentence.js";
import { slotName } from "./overview.js";
import { OWN, allowed, into, isChosen, isOwn, withCount, withOut, withPick } from "./choice.js";

const COMMAND_LINE = "https://github.com/breferrari/inkswitch#readme";
const MB = 1024 * 1024;

const button = (text, onclick, more = {}) => element("button", { type: "button", className: "alt", onclick, ...more }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const note = (...text) => element("p", { className: "note" }, ...text);
const link = (text, address) => element("a", { className: "alt button", href: address, target: "_blank", rel: "noopener noreferrer" }, text);

/** What the page calls the firmware in a slot. The reader gave the name. */
const called = (slot, i) => slot.name ?? `the firmware in the ${slotName(i)} slot`;
const titleOf = (pick, offers) => (isOwn(pick) ? "A file of your own" : [pick, offers.get(pick).version].filter(Boolean).join(" "));

/** The name of a file that has its place. The checksum says it best, then the pick, and for one of the owner's own the file itself. */
export const fileTitle = (pick, { whose, release, name, version }) =>
  (whose ? [whose, release] : isOwn(pick) ? [name ?? "A file of your own", name && version] : [pick]).filter(Boolean).join(" ");

/** Nothing can be chosen on this reader now, and why. */
export function drawNoChoice(why, rest) {
  return [element("h1", {}, "No other firmware can go on it now"), element("p", {}, element("b", {}, "Nothing was written to your reader.")), element("ul", { className: "reasons" }, element("li", {}, sentence(why))), ...rest];
}

/** GitHub gave no list, or not each of them. */
const noAnswer = (ask) => element("div", { className: "note", role: "status" }, element("p", {}, "GitHub didn't answer, so the page can't show the newest versions, and it can't compare the files with the ones there."), button("Ask GitHub again", ask));

/** `offers` has for each firmware its version, its size, where it is, and whether the one that stays is the same. `turn(choice)` is called with each change, and `next()` to go on. */
export function drawChoose({ model, slots, offers, answered }, choice, { turn, next, ask }) {
  const { both, one, out } = allowed(slots), room = into(choice, slots), chosen = isChosen(choice, slots);
  const whole = slots.map((slot, i) => ({ ...slot, i })).filter((slot) => slot.whole), names = whole.map((slot) => called(slot, slot.i)).join(" and ");
  const many = (count, title, text, can = true) =>
    element("button", { type: "button", className: "many", ariaPressed: String(choice.count === count), disabled: !can, onclick: () => turn(withCount(choice, count)) }, element("b", { ariaHidden: "true" }, String(count)), element("span", {}, element("strong", {}, title), element("small", {}, text)));
  const cannotStay = whole.filter((slot) => slot.cannotStay);
  return [
    element("h1", {}, "How many new firmwares?"),
    element(
      "div",
      { className: "pair", role: "group", ariaLabel: "How many new firmwares" },
      both ? many(1, "Replace one", "Keep the other", one) : many(1, "Add one", `Keep ${names}`, one),
      many(2, both ? "Replace both" : "Two new ones", `${names} ${both ? "go, but stay" : "goes, but stays"} in your backup`),
    ),
    cannotStay.length ? element("ul", { className: "reasons" }, cannotStay.map(({ cannotStay: why }) => element("li", {}, sentence(why)))) : null,
    ...(choice.count === 1 && both
      ? [
          element("h2", { id: "goes" }, "Which one goes?"),
          element("div", { className: "actions close", role: "group", "aria-labelledby": "goes" }, whole.map((slot) => button([called(slot, slot.i), element("small", {}, `${slotName(slot.i)} slot`)], () => turn(withOut(choice, slot.i)), { ariaPressed: String(choice.out === slot.i), disabled: !out[slot.i] }))),
        ]
      : []),
    ...(room.length ? drawPicks({ model, offers, answered }, choice, { turn, ask }) : []),
    actions(button(chosen ? "Go on" : missing(choice, room), next, { className: "go", disabled: !chosen }), chosen && choice.count === 2 ? element("small", {}, "To change one, press it again.") : null),
  ];
}

function drawPicks({ model, offers, answered }, choice, { turn, ask }) {
  const { count, picks } = choice, full = count === 2 && picks.length === 2;
  const card = (pick, title, text, off) => element("button", { type: "button", className: "fw", ariaPressed: String(picks.includes(pick)), disabled: Boolean(off) || (full && !picks.includes(pick)), onclick: () => turn(withPick(choice, pick)) }, element("b", {}, title), element("small", {}, off || text));
  const own = OWN.slice(0, count === 2 && picks.includes(OWN[0]) ? 2 : 1).map((pick, i) => card(pick, i ? "Another file of your own" : "A file of your own", `Any firmware for the ${model}`));
  const of = ([name, offer]) => card(name, name, offer.version ? `${offer.version}, ${(offer.size / MB).toFixed(1)} MB` : `From ${offer.from}`, offer.stays && "The newest one is on your reader, and stays");
  return [element("h2", { id: "picks" }, count === 2 ? "Pick two" : "Pick one"), answered ? null : noAnswer(ask), element("div", { className: "fws", role: "group", "aria-labelledby": "picks" }, [...offers].map(of), own)];
}

function missing({ count, picks }, room) {
  if (!count) return "Choose 1 or 2";
  if (!room.length) return "Choose which one goes";
  if (count === 1) return "Pick a firmware";
  return picks.length ? "Pick one more" : "Pick two firmwares";
}

/** What the page can say of a file, by how it was compared. */
function told(pick, { whose, release, name, version, fromPackage, hasHash }) {
  const calls = name ? `It calls itself ${[name, version].filter(Boolean).join(" ")}. ` : "It doesn't say its name. ";
  return [
    whose ? (release ? "GitHub has the same checksum for it. " : "It has the checksum of a file that is known here. ") : `${isOwn(pick) ? calls : ""}Nothing was compared, only that the file is whole. `,
    fromPackage ? "Only the firmware in it is used, and not the loader and the partition table that it has too. " : "",
    hasHash ? "" : "It has no hash in it, so some damage would not be noticed. ",
  ].join("").trim();
}

/** Why a file has no place, with what the owner can do. */
const WHY = {
  "not-chosen": ({ whose, release }) => `It is ${[whose, release].filter(Boolean).join(" ")}, and you didn't choose that one. To take it, go back.`,
  enough: () => "Each firmware has its file already.",
  "calls-itself": ({ name, version }, picks) => `It calls itself ${[name, version].filter(Boolean).join(" ")}, and not ${picks.join(" or ")}. Give the file that you chose, or take it as a file of your own.`,
  another: (_, picks) => `GitHub has no file with this checksum for ${picks.join(" or ")}. Download it again, or take it as a file of your own.`,
  "no-answer": (_, picks) => `The page couldn't compare it with the files of ${picks.join(" or ")}, because GitHub didn't answer. Ask again, or take it as a file of your own.`,
};

/**
 * `got` has the file for each pick. `waiting` are files without a place yet, each with what `place` said, and `refused` those that no reader of this
 * model takes.
 */
export function drawFiles({ picks, offers, got, waiting, refused, answered, busy }, { take, drop, settle, own, leave, back, next, ask }) {
  const two = picks.length > 1, ready = picks.every((pick) => got.has(pick));
  return [
    element("h1", {}, two ? "Get the two files" : "Get the file"),
    element("p", {}, `${picks.every(isOwn) ? `Give ${two ? "them" : "it"} here.` : `${two ? "Each" : "It"} comes from the project that makes it. Download ${two ? "them, and give both here, in any order" : "it, and give it here"}.`} The page only reads ${two ? "them" : "it"}, and nothing leaves your computer.`),
    answered || picks.every((pick) => !offers.get(pick)?.listed) ? null : noAnswer(ask),
    element("ul", { className: "gets", ariaLabel: "The files" }, picks.map((pick) => drawOne(pick, offers, got.get(pick), drop))),
    ready ? null : chooser(two, take),
    element("div", { role: "status" }, busy ? element("p", {}, `Looking at ${busy}.`) : null, waiting.map((one) => drawWaiting(one, offers, { settle, own, leave })), refused.map(({ file, why }) => element("p", { className: "note" }, element("code", {}, file), element("br"), sentence(why)))),
    actions(button(ready ? "Go on" : two ? "Give both files first" : "Give the file first", next, { className: "go", disabled: !ready }), button("Back", back)),
  ];
}

function drawOne(pick, offers, file, drop) {
  const offer = offers.get(pick), title = file ? fileTitle(pick, file) : titleOf(pick, offers);
  const text = file ? [element("code", {}, file.file), element("br"), told(pick, file)] : [isOwn(pick) ? "You have it already." : offer.address ? element("code", {}, offer.address.split("/").at(-1)) : `Take the file for your reader from ${offer.from}.`];
  const side = file ? button("Another file", () => drop(pick), { ariaLabel: `Another file for ${title}` }) : isOwn(pick) ? null : link(offer.address ? "Download" : "Open its page", offer.address ?? offer.page);
  return element("li", { className: "get" }, element("span", {}, element("strong", {}, title), element("small", {}, text)), side);
}

function drawWaiting(one, offers, { settle, own, leave }) {
  const { file, says } = one;
  const choices = says.ask ? says.ask.map((pick) => button(titleOf(pick, offers), () => settle(one, pick))) : says.instead.slice(0, 1).map((pick) => button("Take it as a file of my own", () => own(one, pick)));
  return element("div", { className: "note" }, element("p", {}, element("code", {}, file), element("br"), says.ask ? "No checksum says which one this is. What is it?" : WHY[says.why](one, says.instead)), actions(...choices, button("Leave it out", () => leave(one))));
}

/** Files can be dropped on it, or picked in the browser's window. */
function chooser(two, take) {
  const input = element("input", { type: "file", multiple: true, onchange: ({ target }) => target.files.length && take(target.files) });
  const zone = element("label", { className: "file drop" }, `Drop the ${two ? "files" : "file"} here, or choose ${two ? "them" : "it"}: `, input);
  zone.addEventListener("dragover", (event) => (event.preventDefault(), zone.classList.add("over")));
  zone.addEventListener("dragleave", () => zone.classList.remove("over"));
  zone.addEventListener("drop", (event) => (event.preventDefault(), event.dataTransfer.files.length && take(event.dataTransfer.files)));
  return zone;
}

/** The end, as long as the page writes nothing. `after` has a title and a text for each slot. */
export function drawReady(after, back, rest) {
  return [
    element("h1", {}, "The files fit your reader"),
    element("p", {}, "This is what you chose:"),
    element("ul", { className: "pair", ariaLabel: "The slots afterwards" }, after.map(({ title, text }, i) => element("li", { className: "slot" }, element("span", {}, `${i ? "Second" : "First"} slot`), element("strong", {}, title), element("small", {}, text)))),
    note("This page can't change a reader yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " can."),
    element("p", {}, element("b", {}, "Nothing was written to your reader.")),
    actions(button("Back", back)),
    ...rest,
  ];
}

