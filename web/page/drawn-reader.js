// The drawn reader beside the steps. It shows a boot menu that can be tried, or what is on the screen of the owner's reader now.
import { element } from "./element.js";
import { liveKey, namedKey } from "./keys.js";
import { Menu } from "./menu.js";
import { drawShape } from "./shape.js";

const CLICK = matchMedia("(pointer: coarse)").matches ? "Tap" : "Click";
const STARTS_IN = 1100; // ms, so that "Starting" can be read

export class DrawnReader {
  #place;
  #arrives;

  constructor(place) {
    this.#place = place;
  }

  /** A boot menu with these two firmwares, and keys that work. `marks` are the roles of the keys to point at. */
  menu(shape, rows, marks = []) {
    const menu = new Menu(rows), told = element("span", { className: "told", role: "status" });
    const act = (what) => {
      what();
      draw();
      told.textContent = menu.told;
      clearTimeout(this.#arrives);
      if (menu.state === "starting") this.#arrives = setTimeout(() => act(() => menu.arrive()), STARTS_IN);
    };
    const { screen, caption } = this.#show(shape, (role) => liveKey(role, menu, (key) => act(() => menu.press(key)), marks.includes(role)), told);
    const draw = () => {
      screen.replaceChildren(...(menu.state === "started" ? started(menu) : list(menu, (row) => act(() => menu.tap(row)))));
      screen.classList.remove("blink");
      void screen.offsetWidth; // the browser starts the animation anew only after it looked
      screen.classList.add("blink");
      caption.textContent = menu.state === "started" ? `${CLICK} Reset to open the menu again.` : `${CLICK} a key to try the menu.`;
    };
    draw();
  }

  /** The reader is on, with a book, and on the cable. */
  reading(shape) {
    this.#still(shape, [title("Chapter 3"), element("div", { className: "lines", ariaHidden: "true" })], { cable: true });
  }

  /** The reader sleeps, on the cable. `marks` are the keys that wake it. */
  asleep(shape, marks) {
    this.#still(shape, [], { cable: true, marks });
  }

  /** A model that inkswitch does not work on yet. */
  later(shape, name) {
    this.#still(shape, [title(name), element("div", { className: "lines short", ariaHidden: "true" }), element("div", { className: "last", ariaHidden: "true" }), element("p", { className: "tbc" }, "To be continued")]);
  }

  #still(shape, content, { cable = false, marks = [] } = {}) {
    const { screen, drawn } = this.#show(shape, (role) => namedKey(role, marks.includes(role), !marks.length));
    screen.append(...content);
    if (cable) drawn.append(element("div", { className: "cable" }));
  }

  #show(shape, make, ...more) {
    clearTimeout(this.#arrives);
    const screen = element("div", { className: "screen", role: "group", ariaLabel: "The screen of the drawn reader" }), caption = element("small", { className: "caption" });
    const drawn = drawShape(this.#place, shape, screen, make);
    this.#place.replaceChildren(drawn, caption, ...more);
    return { screen, caption, drawn };
  }
}

const title = (text) => element("div", { className: "title" }, text);

function list(menu, tap) {
  const row = ({ name, version }, i) =>
    element("div", { className: i === menu.marked ? "row marked" : "row", onclick: () => tap(i) }, name,
      element("span", {}, version, element("span", {}, i === menu.last ? "last used" : "")));
  return [
    title("Choose a firmware"),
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
