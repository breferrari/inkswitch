// Draws what the page does with the connected reader, and what it found.
import { element } from "./element.js";
import { COMMAND_LINE } from "./links.js";
import { sentence } from "./sentence.js";
import { drawOverview, slotName } from "./overview.js";

const GUIDE = "https://github.com/breferrari/inkswitch/blob/main/docs/install-and-ways-back.md";
const PAGE = "https://github.com/breferrari/inkswitch";

/** For each kind of stop: what it is, and what the owner can do. The reasons themselves come from the rules. */
const STOPS = {
  "no-answer": () => ["Your reader doesn't answer", "Take the cable off, plug it in again and connect once more. If that doesn't help, try another cable: some only charge."],
  locked: () => ["This reader is locked", "Its maker or its seller closed it. Nobody can open it again, so inkswitch can't be put on it."],
  "lock-unread": () => ["The page can't tell whether this reader is locked", "So it changes nothing. Take the cable off, plug it in again and connect once more."],
  newer: () => ["Another version of inkswitch is on it", ["This page doesn't know that version, so it changes nothing. Load the page again to get its newest version. If you keep a copy of the page, ", element("a", { href: PAGE }, "the newest one is on GitHub"), "."]],
  "other-reader": (name) => [`This doesn't look like the ${name}`, "It is another reader, or its layout is one that this page doesn't know. inkswitch isn't put on it, because it might not start afterwards."],
  "other-model": (name) => ["The firmware on it was made for another model", `Look at the name on the box or in your order once more. If it isn't the ${name}, pick the right reader instead. If it is, that firmware is the wrong one for it. This page can't replace it. Put the right one on with its maker's installer, then come back.`],
  damaged: () => ["The page can't tell what is on it", "So it changes nothing."],
};

/** Only a build that can write has `restore`. */
const back = (restore) => (restore ? element("button", { type: "button", className: "alt", onclick: restore }, "Restore a backup") : null);

/** `told`: whether the reader took the restart. */
const byHand = (told) => element("p", { className: "soft" }, `To use your reader again, take the cable off and press Power. ${told ? "The page also told it to restart. " : ""}If its screen stays as it is, press Reset and then Power. `, element("a", { href: GUIDE }, "More ways"), ".");
const again = (start) => element("div", { className: "actions" }, element("button", { type: "button", className: "alt", onclick: start }, "Start again"));

/** Gives the elements, `tell(text)` for what happens meanwhile, and `read(slot, done, all)` once the long part begins. `stop` ends that. */
export function drawLooking(name, stop) {
  const now = element("p", { role: "status" }, "Restarting it, so that it answers the page.");
  const say = (text) => now.textContent === text || (now.textContent = text); // A screen reader says it again at each change.
  const bar = element("progress", { max: 1, value: 0, "aria-label": "How much of this firmware is read" });
  const button = element("button", { type: "button", className: "alt", onclick: () => ((button.disabled = true), stop()) }, "Stop");
  const long = element("div", { hidden: true }, bar, element("p", { className: "soft" }, "This takes about half a minute for each firmware, and longer on a slow connection. The page only reads. Nothing is written to your reader."), element("div", { className: "actions" }, button));
  const read = (slot, done, all) => {
    long.hidden = false;
    bar.value = done / all;
    say(`Reading the firmware in the ${slotName(slot)} slot.`);
  };
  const tell = (text) => {
    long.hidden = true;
    say(text);
  };
  const drawn = [element("h1", {}, `Looking at your ${name}`), now, element("p", { className: "soft" }, "Keep the cable plugged in. The reader's screen doesn't change, and that's normal."), long];
  return { drawn, tell, read };
}

export const drawStop = (name, found, told, start) => [...drawReason(name, found), byHand(told), again(start)];

function drawReason(name, { stop, reasons }) {
  const [title, what] = STOPS[stop](name);
  return [
    element("h1", {}, title),
    element("p", {}, element("b", {}, "Nothing was written to your reader.")),
    element("p", {}, what),
    reasons.length ? element("ul", { className: "reasons" }, reasons.map((reason) => element("li", {}, sentence(reason)))) : null,
  ];
}

/** The one stop that leaves the backup open. */
export const drawOtherModel = (name, { stop, reasons }, { save, restore, leave }) => [
  ...drawReason(name, { stop, reasons }),
  element("p", {}, "You can still save a backup of what is on it."),
  element("div", { className: "actions" }, element("button", { type: "button", className: "go", onclick: save }, "Save a backup"), back(restore), element("button", { type: "button", className: "alt", onclick: leave }, "Not now")),
];

/** A reader that the page can only put a backup on. */
export const drawRepair = (name, found, { restore, leave }) => [
  ...drawReason(name, found),
  element("p", {}, "Do you have a backup of this very reader? That can bring it back. If a restore was cut off, give the same two files again."),
  element("p", { className: "soft" }, "With Not now your reader stays as it is and seems frozen: its keys do nothing until you start it by hand."),
  element("div", { className: "actions" }, element("button", { type: "button", className: "go", onclick: restore }, "Restore a backup"), element("button", { type: "button", className: "alt", onclick: leave }, "Not now")),
];

const EARLIER = "If you began one, your earlier backup still has what was here. Restore that first.";

/** `checked` is false if GitHub gave no list. */
export function drawFound(name, found, overview, checked, { save, restore, leave }) {
  const with_ = { absent: "inkswitch isn't on it yet.", whole: "inkswitch is on it.", partial: "A part of inkswitch is on it. An install that was cut off looks like this." }[found.inkswitch];
  return [
    element("h1", {}, `This fits the ${name}`),
    element("p", {}, `${with_ ?? ""} Nothing was written to your reader.`),
    ...drawOverview(overview, found.inkswitch),
    checked ? null : element("p", { className: "note" }, "GitHub gave no list of releases, so the page didn't check whether the firmware on it was made for another model."),
    overview.slots.some(({ holds }) => holds === "damaged") ? element("p", { className: "note" }, `One slot has a damaged firmware. A set-up that was cut off looks like this. ${EARLIER} A backup that you save now has the damage in it.`) : null,
    restore && overview.slots.some(({ holds }) => holds === "nothing") ? element("p", { className: "soft" }, `Was a set-up cut off on this reader? Then a slot can look empty that wasn't. ${EARLIER} A backup that you save now is of your reader after the cut.`) : null,
    found.notes.length ? element("ul", { className: "reasons" }, found.notes.map((note) => element("li", {}, sentence(note)))) : null,
    element("p", { className: "note" }, ...(restore ? ["This page can set up your reader and restore a backup. Neither was tried from a page on a real reader yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " was."] : ["This page can save a backup and help you choose, and can't change a reader yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " can."])),
    element("p", { className: "soft" }, "Your reader stays awake while it waits, and that uses its battery. Not now restarts it."),
    element("div", { className: "actions" }, element("button", { type: "button", className: "go", onclick: save }, "Save a backup"), back(restore), element("button", { type: "button", className: "alt", onclick: leave }, "Not now")),
  ];
}

/** What follows any end: how to use the reader again, and the way back to the start. */
export const rest = (told, start) => [byHand(told), again(start)];

/** After the backup: the way on. */
export const drawOnward = (next) => element("div", { className: "actions" }, element("button", { type: "button", className: "go", onclick: next }, "Choose the firmwares"));

/** The same if the reader is still connected. `leave` restarts it. */
export const drawStays = (next, leave) => [
  element("p", { className: "soft" }, "Your reader is still connected, so its screen stays as it is and its keys do nothing. Not now restarts it."),
  element("div", { className: "actions" }, element("button", { type: "button", className: "go", onclick: next }, "Choose the firmwares"), notNow(leave)),
];
export const notNow = (leave) => element("button", { type: "button", className: "alt", onclick: leave }, "Not now");

/** With a part of inkswitch there is something to end first. */
export const drawPart = () => element("p", { className: "note" }, "A part of inkswitch is on your reader. Run the command that was cut off again, or restore the backup from before it. Then come back.");

/** After the backup of a reader whose firmware is another model's. */
export const drawNoWay = () => element("p", { className: "note" }, "The firmware on it was made for another model, so this page doesn't go on from here.");

/** The owner ended it. */
export const drawStopped = (told, start) => [element("h1", {}, "You stopped it"), element("p", {}, element("b", {}, "Nothing was written to your reader.")), byHand(told), again(start)];

/** The connection ended before the page knew enough. */
export function drawLost(why, told, start) {
  return [
    element("h1", {}, "The connection ended"),
    element("p", {}, element("b", {}, "Nothing was written to your reader.")),
    element("p", {}, "Check that the cable sits well, and that no other program or window uses the reader. Then try again."),
    element("ul", { className: "reasons" }, element("li", {}, sentence(why))),
    byHand(told),
    again(start),
  ];
}

