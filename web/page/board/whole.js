// Draws everything that is on the reader, everything that is written and what stays, from what the page knows before the click.
import { element } from "../element.js";
import { nameOf, titleOf } from "./draw.js";

const SETTINGS = "Your settings, with your Wi-Fi networks and passwords";
const PLACES = ["First slot", "Second slot"];
const list = (title, all) => [element("h3", {}, title), element("ul", {}, all.map((text) => element("li", {}, text)))];
const called = (...words) => words.filter(Boolean).join(" ");

/** What is said of each slot with a firmware that may not keep to the read-only mark: its own update could go over the other one. Nothing where the slots get no mark. */
export function drawIgnores({ wanted, names, isMarked }) {
  const { slots, changed, filled } = wanted, ignores = (i) => (changed.includes(i) ? wanted.at(i).file : slots[i])?.ignoresMark;
  return slots.map((_, i) => (isMarked && filled.length > 1 && filled.includes(i) && ignores(i) ? `Don't use the update of ${names[i]} itself. It may replace the other one.` : null));
}

/** `names` has what the menu will call the firmware in each slot, and `isMarked` counts where two are there. */
export function drawWhole(view) {
  const { wanted, offers, names, hasMenu, isMarked } = view;
  const { slots, changed, filled } = wanted;
  const now = slots.map((slot, i) => `${PLACES[i]}: ${titleOf(slot) ? called(titleOf(slot), slot.whole && slot.version) : "empty"}`);
  return element("div", { className: "all" },
    list("On your reader now", [...now, SETTINGS, "Other things your firmware keeps on the reader", "A crash report, if there is one"]),
    list("What is written", [
      ...(hasMenu ? [] : ["The boot menu"]),
      ...changed.map((i) => `${PLACES[i]}: ${called(names[i] || nameOf(wanted.at(i).pick, offers), offers.get(wanted.at(i).pick)?.version)}`),
      "The names in the menu",
      ...(filled.length > 1 && isMarked ? ["Both slots are marked as read-only, so that no firmware puts its own update over the other one. To update one, come back to this page.", ...drawIgnores(view).filter(Boolean)] : []),
    ]),
    list("What stays", ["Your books and everything else on the card", SETTINGS, ...filled.filter((i) => !changed.includes(i)).map((i) => `${PLACES[i]}: ${called(names[i], slots[i].version)}`)]));
}
