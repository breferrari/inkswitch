// The drawn reader beside the steps, with a boot menu that can be tried.
import { element } from "./element.js";
import { Menu } from "./menu.js";

const STARTS_IN = 1100; // ms, so that "Starting" can be read

/** Draws a reader with these two firmwares into `place`. */
export function drawReader(place, rows) {
  const menu = new Menu(rows);
  const screen = element("div", { className: "screen", role: "group", ariaLabel: "The screen of the drawn reader" });
  const keys = element("div", { className: "keys", role: "group", ariaLabel: "Keys of the drawn reader" });
  const caption = element("small", { className: "caption" });
  const told = element("span", { className: "told", role: "status" });

  const act = (what) => {
    const held = keys.contains(document.activeElement);
    const state = menu.state;
    what();
    draw();
    if (held && !keys.contains(document.activeElement)) keys.firstChild.focus();
    told.textContent = menu.told;
    if (menu.state === "starting" && state !== "starting") setTimeout(() => act(() => menu.arrive()), STARTS_IN);
  };
  const draw = () => {
    screen.replaceChildren(...(menu.state === "started" ? started(menu) : list(menu, (row) => act(() => menu.tap(row)))));
    screen.classList.remove("blink");
    void screen.offsetWidth; // the browser starts the animation anew only after it looked
    screen.classList.add("blink");
    if ([...keys.children].map((key) => key.textContent).join() !== menu.keys.join()) {
      keys.replaceChildren(...menu.keys.map((key) => element("button", { type: "button", onclick: () => act(() => menu.press(key)) }, key)));
    }
    caption.textContent = menu.state === "started" ? "Reset brings the menu back" : "Go on, try the menu";
  };
  draw();
  place.replaceChildren(element("div", { className: "case" }, screen, element("div", { className: "home" })), keys, caption, told);
}

function list(menu, tap) {
  const row = ({ name, version }, i) =>
    element("div", { className: i === menu.marked ? "row marked" : "row", onclick: () => tap(i) }, name,
      element("span", {}, version, element("span", {}, i === menu.last ? "last used" : "")));
  return [
    element("div", { className: "title" }, "Choose a firmware"),
    ...menu.rows.map(row),
    menu.state === "starting" ? element("p", { className: "say" }, `Starting ${menu.rows[menu.marked].name} ...`) : null,
    element("div", { className: "keys-say" },
      menu.counts ? element("p", {}, "Starts the last used in 30 seconds") : null,
      element("p", {}, "Left/Right: move \u00a0Power: select")),
  ].filter(Boolean);
}

function started({ rows, marked }) {
  return [element("div", { className: "started" }, rows[marked].name, element("span", {}, rows[marked].version))];
}
