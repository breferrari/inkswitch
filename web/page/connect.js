// Draws what the page does with the connected reader, and what it found.
import { element } from "./element.js";

const GUIDE = "https://github.com/breferrari/inkswitch/blob/main/docs/install-and-ways-back.md";
const COMMAND_LINE = "https://github.com/breferrari/inkswitch#readme";
const PAGE = "https://github.com/breferrari/inkswitch";

/** For each kind of stop: what it is, and what the owner can do. The reasons themselves come from the rules. */
const STOPS = {
  "no-answer": () => ["Your reader doesn't answer", "Take the cable off, plug it in again and connect once more. If that doesn't help, try another cable: some only charge."],
  locked: () => ["This reader is locked", "Its maker or its seller closed it. Nobody can open it again, so inkswitch can't be put on it."],
  "lock-unread": () => ["The page can't tell whether this reader is locked", "So it changes nothing. Take the cable off, plug it in again and connect once more."],
  newer: () => ["Another version of inkswitch is on it", ["This page doesn't know that version, so it changes nothing. Load the page again to get its newest version. If you keep a copy of the page, ", element("a", { href: PAGE }, "the newest one is on GitHub"), "."]],
  "other-reader": (name) => [`This doesn't look like the ${name}`, "It is another reader, or its layout is one that this page doesn't know. inkswitch isn't put on it, because it might not start afterwards."],
  "other-model": (name) => ["The firmware on it was made for another model", `So this may not be the ${name}. Look at the name on the box or in your order once more.`],
  damaged: () => ["The page can't tell what is on it", "So it changes nothing."],
};

/** `told`: whether the reader took the restart. */
const byHand = (told) => element("p", { className: "soft" }, `To use your reader again, take the cable off and press Power. ${told ? "The page also told it to restart. " : ""}If its screen stays as it is, press Reset and then Power. `, element("a", { href: GUIDE }, "More ways"), ".");
const again = (start) => element("div", { className: "actions" }, element("button", { type: "button", className: "alt", onclick: start }, "Start again"));

/** Gives the elements, and `tell(text)` for what happens meanwhile. */
export function drawLooking(name) {
  const now = element("p", { role: "status" }, "Restarting it, so that it answers the page.");
  return { drawn: [element("h1", {}, `Looking at your ${name}`), now, element("p", { className: "soft" }, "Keep the cable plugged in. The reader's screen doesn't change, and that's normal.")], tell: (text) => (now.textContent = text) };
}

export function drawStop(name, { stop, reasons }, told, start) {
  const [title, what] = STOPS[stop](name);
  return [
    element("h1", {}, title),
    element("p", {}, element("b", {}, "Nothing was written to your reader.")),
    element("p", {}, what),
    reasons.length ? element("ul", { className: "reasons" }, reasons.map((reason) => element("li", {}, sentence(reason)))) : null,
    byHand(told),
    again(start),
  ];
}

/** `checked` is false if GitHub gave no list. */
export function drawFound(name, found, checked, told, start) {
  const with_ = { absent: "inkswitch isn't on it yet.", whole: "inkswitch is on it.", partial: "A part of inkswitch is on it. An install that was cut off looks like this." }[found.inkswitch];
  return [
    element("h1", {}, `This fits the ${name}`),
    element("p", {}, `${with_ ?? ""} Nothing was written to your reader.`),
    checked ? null : element("p", { className: "note" }, "GitHub gave no list of releases, so the page didn't check whether the firmware on it was made for another model."),
    found.notes.length ? element("ul", { className: "reasons" }, found.notes.map((note) => element("li", {}, sentence(note)))) : null,
    element("p", { className: "note" }, "This page can't save or change a reader yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " can."),
    byHand(told),
    again(start),
  ];
}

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

/** The rules say a reason without a capital letter, for the command line. */
const sentence = (text) => `${text[0].toUpperCase()}${text.slice(1).replace(/\.+$/, "")}.`;
