// Draws what is on the reader and what it gets, on one screen: a box for each slot, the firmwares to pick, and a place for each file that is missing.
import { element } from "../element.js";
import { OWN } from "./state.js";
import { drawIgnores, drawWhole } from "./whole.js";

const WHICH = { current: "Current", previous: "Previous", nightly: "Nightly" };
const FAULTS = {
  damaged: "That file is damaged.",
  model: "That file was made for another model.",
  long: "That file is too big for this reader.",
  version: "That version doesn't work with inkswitch.",
  none: "That file is not a firmware.",
};
const MINE = "My firmware";

const button = (text, onclick, className = "alt", more = {}) => element("button", { type: "button", className, onclick, ...more }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
/** A link that does something on this page. */
export const quiet = (text, act) => element("a", { href: "#", className: "quiet", onclick: (event) => (event.preventDefault(), act()) }, text);

/** What the page calls what is in a slot now, or null where nothing is. */
export const titleOf = ({ whole, damaged, name }) => (damaged ? "Damaged firmware" : whole ? (name ?? MINE) : null);
/** What it calls a pick. */
export const nameOf = (pick, offers) => (pick === OWN ? MINE : offers.get(pick).under);

/**
 * `view` has what is `wanted`, the `offers` by their picks, whether all lists `answered`, the name of the `model`, which box is `open` and which shows its `versions`, what stands against the names as `fault`, what is wrong with the last file as `refused`, the `names` in the menu, whether everything that changes is unfolded as `isWhole`, whether the reader `hasMenu` already, and whether two slots get the read-only mark as `isMarked`.
 * `act` has what each button does. Without `act.restore` there is no link to it.
 */
export function drawBoard(view, act) {
  const { wanted, offers, open, refused, fault } = view, { slots } = wanted;
  const title = drawTitle(view), isReady = wanted.isReady(fault), can = isReady && open === null;
  const gone = wanted.changed.map((i) => titleOf(slots[i])).filter(Boolean);
  return [
    element("h1", {}, title ? "This is what your reader gets" : "This is on your reader"),
    title && !wanted.isShort ? null : element("p", {}, drawWhat(slots, wanted)),
    element("ul", { className: "pair", "aria-label": "The slots for a firmware" }, slots.map((_, i) => drawBox(i, view, act))),
    ...(open === null ? [] : drawFirmwares(view, act)),
    ...slots.map((_, i) => (wanted.lacks(i) ? drawDrop(i, wanted.at(i).pick, offers, act) : null)),
    refused ? drawRefused(refused, view, act) : null,
    can ? element("ul", { className: "reasons" }, ["Your books stay.", ...drawGone(gone), "Keep the cable in until it's done. If it comes out, your reader may not start until you fix it here."].map((text) => element("li", {}, text))) : null,
    actions(can ? button(title, act.go, "go") : null, element("span", { className: "together" }, button("Cancel", act.cancel), act.restore ? quiet("Restore a backup", act.restore) : null)),
    can ? element("details", { open: view.isWhole, ontoggle: ({ target }) => act.whole(target.open) }, element("summary", {}, "Everything that changes"), drawWhole(view)) : null,
  ];
}

function drawWhat(slots, wanted) {
  const there = slots.map(titleOf), bad = slots.findIndex(({ whole, against }) => whole && against === "menu");
  if (!slots.some(({ whole, against }) => whole && against !== "start")) return "Nothing on it can start. Give it a firmware.";
  if (there.every(Boolean)) return "Replace one, or both.";
  return bad >= 0 && !wanted.stays(1 - bad) ? `Pick two firmwares. ${theOne(there[bad])} doesn't work beside the boot menu.` : "Add a second firmware.";
}
/** `The stock one`, where it is called a firmware. */
const theOne = (name) => (name.endsWith(" firmware") ? `The ${name.slice(0, -" firmware".length).toLowerCase()} one` : name);

const drawGone = (gone) => (gone.length ? [`${gone.join(" and ")} ${gone.length > 1 ? "are removed. They stay" : "is removed. It stays"} in your backup.`] : []);

/** What the button does, in its own words, or null while nothing is chosen. */
function drawTitle({ wanted, offers, fault }) {
  const changed = wanted.changed.map((i) => ({ was: titleOf(wanted.slots[i]), now: wanted.at(i).pick === OWN ? "my firmware" : nameOf(wanted.at(i).pick, offers) }));
  if (!changed.length) return wanted.isRenamed && !fault ? "Change the names" : null;
  const [one, other] = changed;
  if (!other) return one.was ? `Replace ${one.was} with ${one.now}` : `Add ${one.now}`;
  if (Boolean(one.was) === Boolean(other.was)) return one.was ? "Replace both" : "Add both";
  const [old, added] = one.was ? [one, other] : [other, one];
  return `Replace ${old.was} and add ${added.now}`;
}

function drawBox(i, view, act) {
  const { wanted, open } = view, was = titleOf(wanted.slots[i]), { pick } = wanted.at(i), ignores = wanted.isReady(view.fault) ? drawIgnores(view)[i] : null;
  const opens = (text) => button(text, () => act.open(open === i ? null : i), "alt", { id: `open-${i}`, ariaExpanded: String(open === i), ariaPressed: String(open === i) });
  const inside = pick ? drawNew(i, view, act, was, ignores) : [element("strong", {}, was ?? "Empty"), element("small", {}, drawState(wanted.slots[i], wanted)), ignores ? element("small", {}, ignores) : null];
  const row = pick ? [opens("Change it"), quiet(was ? `Keep ${was}` : "Leave it empty", () => act.undo(i))] : wanted.may(i) ? [opens(was ? "Replace" : "Add a firmware")] : [];
  return element("li", { className: open === null ? "slot" : open === i ? "slot work" : "slot dim" }, inside, row.length ? element("div", { className: "actions" }, row) : null);
}

function drawState({ whole, damaged, version, against, isLeft }, wanted) {
  if (damaged || against === "start") return "It may not start";
  if (whole) return [version, against === "menu" ? "doesn't work beside the boot menu" : null].filter(Boolean).join(", ");
  if (isLeft) return "Was a set-up cut off? Then restore your backup first.";
  return wanted.slots.some((slot) => slot.whole) ? "Room for a second firmware" : "Room for a firmware";
}

function drawNew(i, { wanted, offers, versions }, act, was, ignores) {
  const { pick, file } = wanted.at(i), offer = offers.get(pick), all = offer ? [...offers].filter(([, one]) => one.under === offer.under) : [];
  const isUntried = offer && (file ? file.isUntried : offer.isUntried), small = (...text) => element("small", {}, ...text);
  return [
    element("strong", {}, nameOf(pick, offers)),
    small(offer?.version ?? (file ? "Your file" : "Needs its file"), ...(all.length > 1 && versions !== i ? [" ", quiet("Another version", () => act.versions(i))] : [])),
    versions === i ? element("div", { className: "actions versions", role: "group", ariaLabel: "The versions" }, all.map(([one, { which, version }]) => button([WHICH[which], small(version ?? "")], () => act.pick(i, one), "alt", { ariaPressed: String(one === pick) }))) : null,
    isUntried ? small("Not tried with inkswitch yet.") : null,
    file && !file.isKnown ? small("Can't check if this is the original.") : null,
    ignores ? small(ignores) : null,
    was ? small(`replaces ${was}`) : null,
  ];
}

/** The firmwares to pick for the open box. If a list is missing, only the owner's own file can be compared with nothing. */
function drawFirmwares({ wanted, offers, answered, model, open }, act) {
  const was = titleOf(wanted.slots[open]), { pick: now } = wanted.at(open);
  const card = (title, text, pick, isPicked) => element("button", { type: "button", className: "fw", ariaPressed: String(isPicked), onclick: () => act.pick(open, pick) }, element("b", {}, title), element("small", {}, text));
  /** The current version stands for a firmware until the owner takes another one. */
  const cardOf = (name) => {
    const [pick, { about }] = [...offers].find(([, { under, which }]) => under === name && which === "current");
    return card(name, about ?? "", pick, offers.get(now)?.under === name);
  };
  const all = answered ? [...new Set([...offers.values()].map(({ under }) => under))].map(cardOf) : [];
  return [
    answered ? null : element("div", { className: "note", role: "status" }, "Couldn't get the list of versions. A file of your own still works. ", quiet("Try again", act.ask)),
    element("div", { className: open ? "joined second" : "joined" }, element("h2", {}, was ? `Replace ${was} with` : "Add"), element("div", { className: "fws", role: "group", ariaLabel: "The firmwares" }, all, card("A file of your own", `Any firmware for the ${model}`, OWN, now === OWN))),
  ];
}

/** Takes the file for one box, by a click or by a drop. */
function drawDrop(i, pick, offers, act) {
  const offer = offers.get(pick), input = element("input", { type: "file", hidden: true, onchange: () => input.files.length && act.take(i, input.files[0]) });
  const from = offer && [element("a", { href: offer.address ?? offer.page, target: "_blank", rel: "noopener noreferrer" }, `Download ${offer.under} from ${offer.from}`), ". Then drop it here, or "];
  const zone = element("div", { className: "file drop" }, from ?? "Drop your file here, or ", button("Choose the file", () => input.click(), "alt", { id: `file-${i}` }), input);
  zone.ondragover = () => zone.classList.add("over");
  zone.ondragleave = () => zone.classList.remove("over");
  zone.ondrop = ({ dataTransfer }) => {
    zone.classList.remove("over");
    if (dataTransfer.files.length) act.take(i, dataTransfer.files[0]);
  };
  return zone;
}

function drawRefused({ at, fault }, { wanted, offers }, act) {
  if (fault !== "other") return element("p", { className: "note", role: "status" }, FAULTS[fault]);
  const { under, version } = offers.get(wanted.at(at).pick);
  return element("p", { className: "note", role: "status" }, `That file is not ${[under, version].filter(Boolean).join(" ")}. `, quiet("Use it anyway", act.anyway));
}
