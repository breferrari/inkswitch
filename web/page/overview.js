// Draws what is on the reader: the two slots, and what lies below them.
import { element } from "./element.js";
import { sentence } from "./sentence.js";

/** The parts of the flash in an owner's words. */
const PURPOSES = {
  settings: "The settings of your firmware, with your Wi-Fi networks and their passwords",
  choice: "Which slot starts",
  slot: "A firmware",
  menu: "The boot menu",
  record: "What inkswitch remembers, such as the names in the menu",
  files: "Files of your firmware",
  crash: "What the last crash left, for the people who make the firmware",
  other: "Something that this page doesn't know",
};
const MB = 1024 * 1024;

export const slotName = (number) => ["first", "second"][number] ?? `${number + 1}th`;
const size = (bytes) => (bytes >= MB ? `${(bytes / MB).toFixed(1)} MB` : `${Math.round(bytes / 1024)} KB`);

/** What happens at a start, by how much of inkswitch is there. With a part of it, that is not known. */
const STARTS = { absent: "Your reader starts this one.", whole: "The boot menu begins on this one." };

const roomsOf = (places) => places.filter(({ purpose }) => purpose === "slot");

export const drawSlots = ({ slots, places }, inkswitch) => element("ul", { className: "pair", "aria-label": "The slots for a firmware" }, slots.map((slot, i) => drawSlot(slot, i, roomsOf(places)[i].size, STARTS[inkswitch])));

/** `read` is false for a backup, whose settings and files the page has. */
export function drawOverview({ slots, places }, inkswitch, { read = true } = {}) {
  const rooms = roomsOf(places);
  const below = places.filter(({ purpose }) => purpose !== "slot");
  return [
    drawSlots({ slots, places }, inkswitch),
    read ? element("p", { className: "soft" }, "The page didn't read your settings, your files or what a crash left. Your books are on the card, and it can't see that.") : null,
    element(
      "details",
      {},
      element("summary", {}, "What else is on it, and where"),
      element(
        "table",
        {},
        element("thead", {}, row("th", "What it is for", "Size", "Begins at", "Its name")),
        element("tbody", {}, [...below, ...rooms].sort((a, b) => a.offset - b.offset).map((place) => row("td", PURPOSES[place.purpose], size(place.size), `0x${place.offset.toString(16).toUpperCase()}`, place.label))),
      ),
    ),
  ];
}

const row = (tag, ...cells) => element("tr", {}, cells.map((cell) => element(tag, tag === "th" ? { scope: "col" } : {}, cell)));

/** What each slot says, in the order in which the eye and a screen reader get it. The reader gave name and version, so they stand alone and in no sentence. */
function drawSlot({ holds, name, version, update, on_trial: onTrial, starts }, number, room, atStart) {
  const [title, ...more] = {
    nothing: () => ["Empty", `Room for a firmware of up to ${size(room)}`],
    whole: () => [name ?? "A firmware that doesn't say its name", version ?? "It doesn't say its version"],
    damaged: () => ["A damaged firmware", "It is cut off or changed, or it is for another chip. Your reader may not start it."],
    unread: () => ["Couldn't be read", "The reader didn't give what is in it."],
  }[holds]();
  const says = [...more, update && sentence(update), onTrial && "The restart that this page asks for is such a start. At that start your reader may go back to the other firmware by itself.", starts && atStart];
  return element("li", { className: "slot" }, element("span", {}, `${number ? "Second" : "First"} slot`), element("strong", {}, title), says.filter(Boolean).map((text) => element("small", {}, text)));
}
