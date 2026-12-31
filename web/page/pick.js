// Draws the first two steps: the choice of the reader, by its brand and its model, and the one that connects it.
import { element } from "./element.js";
import { mayConnect, withBrand, withModel } from "./steps.js";

const ISSUES = "https://github.com/breferrari/inkswitch/issues";
const PORT = "USB JTAG/serial debug unit"; // what the chip calls itself in the list of the browser

const button = (text, className, onclick, more = {}) => element("button", { type: "button", className, onclick, ...more }, text);

/** `models` in the order to show them. `turn(picked)` is called with each choice, and `next()` to go on. A browser that `cannot` talk to a reader gets the link to take along. */
export function drawPick(models, picked, turn, next, cannot) {
  const { brand, model } = picked, goesOn = mayConnect(picked) && !cannot;
  const working = models.filter((one) => one.works);
  const tiles = (id, names, works, chosen, choose) => element("div", { className: "tiles", role: "group", "aria-labelledby": id }, names.map((name) => tile(name, works(name), chosen === name, () => turn(choose(name)))));
  const its = models.filter((one) => one.brand === brand);
  return [
    element("h1", {}, "Two firmwares on one reader"),
    element("p", {}, "Firmware is the software your reader runs. inkswitch lets it hold two, and you choose one when it starts.", goesOn ? " It takes a few minutes, and your books stay." : null),
    element("h2", { id: "brands" }, "Who makes your reader?"),
    tiles("brands", [...new Set(models.map((one) => one.brand))], (name) => working.some((one) => one.brand === name), brand, (name) => withBrand(models, name)),
    element("small", { className: "ask" }, `Only the ${working.map((one) => `${one.brand} ${one.name}`).join(", ")} works so far. Have another? `, element("a", { href: ISSUES }, "Tell us on GitHub"), "."),
    ...(brand
      ? [
          element("h2", { id: "models" }, "Which model?"),
          tiles("models", its.map((one) => one.name), (name) => its.find((one) => one.name === name).works, model?.name, (name) => withModel(picked, its.find((one) => one.name === name))),
        ]
      : []),
    element("div", { className: "actions" }, ...(cannot ? elsewhere() : onward(model, next))),
  ];
}

/** One that does not work yet can be picked too, and looks different. */
const tile = (name, works, chosen, choose) => button(name, works ? "" : "notyet", choose, { ariaPressed: String(chosen), ariaLabel: works ? null : `${name}, not yet` });

function onward(model, next) {
  const why = model && !model.works;
  return [
    model ? button("Continue", "go", () => next(), { disabled: why }) : null,
    why ? element("small", { role: "status" }, element("b", {}, `Not for the ${model.name} yet. `), model.why) : element("small", {}, "Works in Chrome, Edge or Firefox, on a computer. If nothing shows up, try another cable: some only charge."),
  ];
}

const elsewhere = () => [
  element("p", {}, "Open this on a computer, in Chrome, Edge or Firefox."),
  button("Copy the link", "go", async ({ target }) => {
    try {
      await navigator.clipboard.writeText(location.href);
      target.textContent = "Copied";
    } catch {
      target.after(element("p", {}, element("code", { className: "address" }, location.href)));
      target.disabled = true;
    }
  }),
];

/** `connect()` opens the list of the browser, so it has to come from a click. `closed`: that list was closed, and no reader was picked in it. */
export function drawConnect({ alike }, connect, back, closed) {
  return [
    element("h1", {}, "Connect your reader"),
    closed
      ? element("p", {}, "Not in the list? Press Power, or try another cable. Some cables only charge.")
      : element("p", {}, "Plug it in, and press Power if it's asleep. Your browser then shows a list. Pick ", element("b", {}, PORT), ": that is your reader."),
    element("div", { className: "actions" }, button("Connect", "go", connect), button("Back", "alt", back)),
    ...alike.map((name) => element("p", { className: "soft" }, `Box says ${name}? inkswitch doesn't work on that one yet.`)),
  ];
}
