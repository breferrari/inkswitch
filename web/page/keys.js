// The keys of the drawn reader: what each does in the boot menu, its words, and how it goes in when it is pressed.
import { element } from "./element.js";

const DOWN = 160; // ms, so that it can be seen

/** What a key does in the boot menu, as the menu names it. Any other key does nothing there. */
const DOES = { Left: ["Left", "move"], Right: ["Right", "move"], Up: ["Left", "move"], Down: ["Right", "move"], Power: ["Power", "select"], Reset: ["Reset", "restart"] };

function words(role, { state, rows, marked }) {
  if (state === "started") return `${role}: ${role === "Reset" ? "back to the menu" : `up to ${rows[marked].name}`}`;
  return `${role}: ${DOES[role]?.[1] ?? "does nothing here"}`;
}

/** A key that can be pressed. A marked one shows its name, also when nobody points at it. */
export function liveKey(role, menu, press, isMarked) {
  const tag = element("span"), key = element("button", { type: "button", className: isMarked ? "live on" : "live" }, tag);
  const tell = () => (key.ariaLabel = tag.textContent = words(role, menu));
  const rest = () => (tag.textContent = role);
  let up;
  const sink = () => {
    key.classList.add("down");
    clearTimeout(up);
    up = setTimeout(() => key.classList.remove("down"), DOWN);
  };
  tell();
  key.onpointerenter = key.onfocus = tell;
  if (isMarked) {
    rest();
    key.onpointerleave = key.onblur = rest;
  }
  key.onpointerdown = sink;
  key.onclick = ({ detail }) => {
    if (!detail) sink(); // from the keyboard, so no pointer went down
    if (DOES[role]) press(DOES[role][0]);
    tell();
  };
  return key;
}

/** A key that only says its name: when it is marked, or when it is pointed at. */
export const namedKey = (role, isMarked, canPoint) => element("div", { className: isMarked ? "on" : canPoint ? "live" : "" }, isMarked || canPoint ? element("span", {}, role) : null);
