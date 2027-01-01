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

  /** A boot menu with these firmwares, and keys that work. */
  menu(shape, rows) {
    this.#live(shape, rows, [], `${CLICK} a key to try the menu.`);
  }

  /** The menu that the owner's reader has now, with the keys that open it marked. */
  done(shape, rows) {
    this.#live(shape, rows, ["Power", "Reset"], "Try it. Waking from sleep opens your book, not the menu.");
  }

  /** The same with the firmwares that the reader will have, each with its box as `i`. A name can be typed over: `rename(i, name)` gives what the menu calls it then, and `fault()` what stands against the names. */
  names(shape, rows, { rename, fault }) {
    let say = () => {};
    const field = (row) => element("input", {
      className: "rename", value: row.name, maxLength: 32, ariaLabel: `Name ${rows.indexOf(row) + 1} in the menu`, autocomplete: "off", spellcheck: false,
      oninput: ({ target }) => ((row.name = rename(row.i, target.value)), say(told())),
      onchange: ({ target }) => (target.value = row.name), // an empty one gets back what the page calls it
    });
    const told = () => {
      const wrong = fault();
      return wrong === "same" ? "Give them two different names" : wrong ? `The menu can't show ${wrong}` : `${CLICK} a name to change it`;
    };
    if (rows.length > 1) return void (say = this.#live(shape, rows, [], told(), field));
    const { screen, caption } = this.#show(shape, (role) => namedKey(role, false, false));
    screen.append(...list(new Menu(rows), () => {}, field));
    say = (text) => (caption.textContent = text);
    say(told());
  }

  /** Gives what changes the words below the reader. */
  #live(shape, rows, marks, usual, field) {
    const menu = new Menu(rows), told = element("span", { className: "told", role: "status" });
    const act = (what) => {
      what();
      draw();
      told.textContent = menu.told;
      clearTimeout(this.#arrives);
      if (menu.state === "starting") this.#arrives = setTimeout(() => act(() => menu.arrive()), STARTS_IN);
    };
    const { screen, caption } = this.#show(shape, (role) => liveKey(role, menu, (key) => act(() => menu.press(key)), marks.includes(role)), told);
    const say = () => (caption.textContent = menu.state === "started" ? `${CLICK} Reset to open the menu again.` : usual);
    const draw = () => {
      screen.replaceChildren(...(menu.state === "started" ? started(menu) : list(menu, (row) => act(() => menu.tap(row)), field)));
      screen.classList.remove("blink");
      void screen.offsetWidth; // the browser starts the animation anew only after it looked
      screen.classList.add("blink");
      say();
    };
    draw();
    return (text) => ((usual = text), say());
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

/** `field(row)` gives what stands for a name that can be changed. Then a tap goes there and starts nothing. */
function list(menu, tap, field) {
  const row = (one, i) =>
    element("div", { className: i === menu.marked ? "row marked" : "row", onclick: field ? null : () => tap(i) }, field ? field(one) : one.name,
      element("span", {}, one.version, element("span", {}, i === menu.last ? "last used" : "")));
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
