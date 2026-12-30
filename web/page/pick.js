// Draws the choice of the reader: its brand, its model, and the question that tells it from another one.
import { element } from "./element.js";
import { UNSURE, answers, mayConnect, withAnswer, withBrand, withModel } from "./steps.js";

const COMMAND_LINE = "https://github.com/breferrari/inkswitch#readme";
const ISSUES = "https://github.com/breferrari/inkswitch/issues";
const NOTHING_WRITTEN = "Nothing was written to your reader.";

const choice = (text, chosen, choose, more = {}) => element("button", { type: "button", ariaPressed: String(chosen), onclick: choose, ...more }, text);

/** `models` in the order to show them. `turn(picked)` is called with each choice, and `next()` to go on. */
export function drawPick(models, picked, turn, next) {
  const brands = [...new Set(models.map((model) => model.brand))];
  const works = (brand) => models.some((model) => model.brand === brand && model.works);
  const tile = (name, can, chosen, choose) => choice([name, can ? null : element("small", {}, "not yet")], chosen, choose, { disabled: !can });
  const { brand, model } = picked;
  return [
    element("h1", {}, "Two firmwares on one reader"),
    element("p", {}, "Add a second firmware next to the one you have, or install two new ones. You pick one in a menu when the reader starts."),
    element("p", { className: "note" }, element("b", {}, "This is a preview."), " It shows what is on your reader and saves a backup. It can't install a firmware yet. The ", element("a", { href: COMMAND_LINE }, "command line"), " can."),
    element("h2", { id: "brands" }, "Who makes your reader?"),
    element("div", { className: "tiles", role: "group", "aria-labelledby": "brands" }, brands.map((name) => tile(name, works(name), brand === name, () => turn(withBrand(picked, name))))),
    element("small", { className: "ask" }, "Have one of these? ", element("a", { href: ISSUES }, "Tell us on GitHub"), "."),
    ...(brand ? drawModels(models.filter((one) => one.brand === brand), picked, tile, turn) : []),
    element(
      "div",
      { className: "actions" },
      element("button", { type: "button", className: "go", disabled: !model, onclick: () => next() }, model ? "Go on" : brand ? "Pick your model" : "Pick a brand first"),
      element("small", {}, "Use Chrome, Edge or Firefox on a computer. If nothing shows up, try another cable: some only charge."),
    ),
  ];
}

function drawModels(models, picked, tile, turn) {
  return [
    element("h2", { id: "models" }, "Which model?"),
    element("div", { className: "tiles", role: "group", "aria-labelledby": "models" }, models.map((model) => tile(model.name, model.works, picked.model?.name === model.name, () => turn(withModel(picked, model))))),
    element("details", {}, element("summary", {}, "Why not the others?"), element("ul", {}, models.filter((model) => !model.works).map((model) => element("li", {}, `${model.name}: ${model.why}`)))),
  ];
}

/** The last look before the page connects. `connect()` opens the browser's list of ports, so it has to come from a click. */
export function drawQuestion(models, picked, turn, back, connect) {
  const { model, said } = picked;
  const [other] = model.questions;
  return [
    element("h1", {}, other ? `Is it really the ${model.name}?` : `Connect your ${model.name}`),
    ...(other
      ? [
          element("p", {}, `The ${other.model} looks the same over the cable, and inkswitch doesn't work on it.`),
          element("h2", { id: "question" }, other.text),
          element("div", { className: "actions close", role: "group", "aria-labelledby": "question" }, answers(model).map((answer) => choice(answer, said === answer, () => turn(withAnswer(picked, answer)), { className: "alt" }))),
        ]
      : []),
    element("div", { role: "status" }, said && !mayConnect(picked) ? refusal(models, picked) : null),
    element("p", { className: "soft" }, "Plug the reader in and wake it. Your browser then shows a list: pick the reader in it. The page looks at what is on it and writes nothing."),
    element("p", { className: "soft" }, "It also asks GitHub for the list of releases, to see whether the firmware on your reader was made for another model. Nothing about your reader is sent."),
    element(
      "div",
      { className: "actions" },
      element("button", { type: "button", className: "go", disabled: !mayConnect(picked), onclick: connect }, "Connect the reader"),
      element("button", { type: "button", className: "alt", onclick: back }, "Back"),
    ),
  ];
}

function refusal(models, { brand, model, said }) {
  if (said === UNSURE) return element("p", { className: "note" }, element("b", {}, "Please find out first."), ` On another reader the boot menu wouldn't work. ${NOTHING_WRITTEN} You can unplug it and come back.`);
  const other = models.find((one) => one.brand === brand && one.name === said);
  return element("p", { className: "note" }, element("b", {}, `inkswitch doesn't work on the ${said} yet, so please don't pick ${model.name} for it.`), ` ${other?.why ?? ""} ${NOTHING_WRITTEN}`);
}
