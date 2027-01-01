// Draws everything that is on the reader, everything that is written and what stays, from what the page knows before the click.
import { element } from "../element.js";
import { nameOf, titleOf } from "./draw.js";

const SETTINGS = "Your settings, with your Wi-Fi networks and passwords";
const PLACES = ["First slot", "Second slot"];
const list = (title, all) => [element("h3", {}, title), element("ul", {}, all.map((text) => element("li", {}, text)))];
const called = (...words) => words.filter(Boolean).join(" ");

/** `names` has what the menu will call the firmware in each slot, and `isMarked` counts where two are there. */
export function drawWhole({ wanted, offers, names, hasMenu, isMarked }) {
  const { slots, changed, filled } = wanted;
  const now = slots.map((slot, i) => `${PLACES[i]}: ${titleOf(slot) ? called(titleOf(slot), slot.whole && slot.version) : "empty"}`);
  const isApart = filled.length > 1 && isMarked, ignore = filled.filter((i) => (changed.includes(i) ? wanted.at(i).file?.ignoresMark : slots[i].ignoresMark));
  return element("div", { className: "all" },
    list("On your reader now", [...now, SETTINGS, "Other things your firmware keeps on the reader", "A crash report, if there is one"]),
    list("What is written", [
      ...(hasMenu ? [] : ["The boot menu"]),
      ...changed.map((i) => `${PLACES[i]}: ${called(names[i] || nameOf(wanted.at(i).pick, offers), offers.get(wanted.at(i).pick)?.version)}`),
      "The names in the menu",
      ...(isApart ? ["Both slots are marked as read-only, so that no firmware puts its own update over the other one. To update one, come back to this page.", ...ignore.map((i) => `Don't use the update of ${names[i]} itself. It may replace the other one.`)] : []),
    ]),
    list("What stays", ["Your books and everything else on the card", SETTINGS, ...filled.filter((i) => !changed.includes(i)).map((i) => `${PLACES[i]}: ${called(names[i], slots[i].version)}`)]));
}
