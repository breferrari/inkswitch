// Draws what the page does with the connected reader, and what stands in the way of going on.
import { quiet } from "./board/draw.js";
import { element } from "./element.js";
import { COMMAND_LINE } from "./links.js";
import { sentence } from "./sentence.js";

const GUIDE = "https://github.com/breferrari/inkswitch/blob/main/docs/install-and-ways-back.md";

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const text = (...all) => element("p", {}, all);
const bold = (words) => element("b", {}, words);
/** The name of a model with its article. An X is said with a vowel. */
const one = (name) => `${/^[AEIOUX]/i.test(name) ? "an" : "a"} ${name}`;

/** Gives the elements, `read(slot, done, all)` for the long part, and `slow()` for a reader that did not answer in time. */
export function drawLooking() {
  const usual = "Its screen won't change.", say = element("p", { className: "soft", role: "status" }, usual);
  const bar = element("progress", { max: 1, value: 0, ariaLabel: "How far it is" });
  const read = (slot, done, all) => {
    if (say.textContent !== usual) say.textContent = usual;
    bar.value = (slot + done / all) / 2;
  };
  return { drawn: [element("h1", {}, "Looking at your reader"), bar, say], read, slow: () => (say.textContent = "Your reader is slow to answer. Trying again.") };
}

/** For each kind of stop its title, what is said, and what its main button does if that is not to lead back. */
const STOPS = {
  unread: () => ["The page can't read your reader", [text(bold("Nothing was written to it.")), text("Try another cable: some only charge. And close any other tab or program that uses the reader.")], "retry"],
  other: (name) => [`This doesn't look like ${one(name)}`, [text("Its chip or its layout is another one, so inkswitch can't go on it.")]],
  made: (name) => [`This doesn't look like ${one(name)}`, [text("The firmware on it was made for another model. Check the name on the box.")]],
  locked: () => ["This reader is locked", [text("Its maker or seller closed it, so inkswitch can't go on it.")]],
  newer: () => ["Your reader has a newer inkswitch", [text("This page is older and doesn't know it. Load the page again.")], "reload"],
  cut: () => ["The set-up was cut off", [text(bold("Your reader may not start now, and that can be fixed.")), text("Restore the backup from before it.")], "restore"],
  repair: () => ["Your reader needs a repair", [text(bold("Your reader may not start now, and that can be fixed.")), text("Restore a backup of it.")], "restore"],
  trial: () => ["An update isn't finished", [text("Unplug your reader and let it start once. Then connect it again.")]],
};

/** `back` leads to the first screen, `retry` to the one that connects, and `restore` to a backup, if this reader and this build can take one. */
export function drawStop(kind, name, { back, retry, restore }) {
  const [title, said, first] = STOPS[kind](name);
  const main = { retry: button("Try again", retry, "go"), reload: button("Load it again", () => location.reload(), "go"), restore: restore && button("Restore a backup", restore, "go") }[first];
  return [
    element("h1", {}, title),
    ...said,
    actions(main, first === "reload" ? null : button("Back", back, main ? "alt" : "go"), restore && first !== "restore" ? quiet("Restore a backup", restore) : null),
  ];
}

/** `told`: whether the reader took the restart. */
const byHand = (told) => element("p", { className: "soft" }, `To use your reader again, take the cable off and press Power. ${told ? "The page also told it to restart. " : ""}If its screen stays as it is, press Reset and then Power. `, element("a", { href: GUIDE }, "More ways"), ".");

/** What follows any end: how to use the reader again, and the way back to the start. */
export const rest = (told, start) => [byHand(told), actions(button("Start again", start))];

/** After the backup, in a build that can write: the reader is still connected. `leave` restarts it. */
export const drawStays = (next, leave) => [
  element("p", { className: "soft" }, "Your reader is still connected, so its screen stays as it is and its keys do nothing. Not now restarts it."),
  actions(button("Go on", next, "go"), button("Not now", leave)),
];

/** After the backup, in a build that cannot. */
export const drawReadOnly = () => element("p", { className: "note" }, "This page can't change a reader yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " can.");

/** After the backup of a reader whose firmware is another model's. */
export const drawNoWay = () => element("p", { className: "note" }, "The firmware on it was made for another model, so this page doesn't go on from here.");

/** The owner ended it. */
export const drawStopped = (told, start) => [element("h1", {}, "You stopped it"), text(bold("Nothing was written to your reader.")), ...rest(told, start)];

/** The connection ended in the middle of a backup. */
export const drawLost = (why, told, start) => [
  element("h1", {}, "The connection ended"),
  text(bold("Nothing was written to your reader.")),
  text("Check that the cable sits well, and that no other program or window uses the reader. Then try again."),
  element("ul", { className: "reasons" }, element("li", {}, sentence(why))),
  ...rest(told, start),
];
