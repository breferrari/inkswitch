// Draws everything that is on the reader, everything that is written and what stays, from what the page knows before the click.
import { element } from "../element.js";
import { nameOf, titleOf } from "./draw.js";

const PLACES = ["First slot", "Second slot"];
const list = (title, all) => [element("h3", {}, title), element("ul", {}, all.map((text) => element("li", {}, text)))];
const called = (...words) => words.filter(Boolean).join(" ");

/** `names` has what the menu will call the firmware in each slot. */
export function drawWhole({ wanted, offers, names }) {
  const { slots, changed, filled } = wanted;
  const now = slots.map((slot, i) => `${PLACES[i]}: ${titleOf(slot) ? called(titleOf(slot), slot.whole && slot.version) : "empty"}`);
  return element("div", { className: "all" },
    list("On your reader now", [...now, "Your settings, with your Wi-Fi networks and passwords", "Other things your firmware keeps on the reader", "A crash report, if there is one"]),
    list("What is written", [
      ...changed.map((i) => `${PLACES[i]}: ${called(names[i] || nameOf(wanted.at(i).pick, offers), offers.get(wanted.at(i).pick)?.version)}`),
      "The names in the menu",
      ...(filled.length > 1 ? ["Both slots are marked as read-only, so that no firmware puts its own update over the other one. To update one, come back to this page."] : []),
    ]),
    list("What stays", ["Your books and everything else on the card", ...filled.filter((i) => !changed.includes(i)).map((i) => `${PLACES[i]}: ${called(names[i], slots[i].version)}`)]));
}
