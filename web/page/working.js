// Draws a set-up while it runs, and how it ends: one bar, and below it the steps of this run.
import { drawWhere } from "./backup.js";
import { element } from "./element.js";
import { sentence } from "./sentence.js";

const TURNS = 110; // ms, as long as a part of an e-ink screen shows the opposite
const calm = matchMedia("(prefers-reduced-motion: reduce)");

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const text = (...all) => element("p", {}, all);
const soft = (...all) => element("p", { className: "soft" }, all);
const bold = (words) => element("b", {}, words);

/** The check mark is cut out of the ink: a pen of 2 by 3 pixels goes through these places. */
const CHECK = [[2, 6], [3, 7], [4, 8], [5, 7], [6, 6], [7, 5], [8, 4], [9, 3], [10, 2]];
function drawBox() {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"), path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  for (const [name, value] of [["viewBox", "0 0 14 14"], ["width", 14], ["height", 14], ["shape-rendering", "crispEdges"], ["aria-hidden", "true"]]) svg.setAttribute(name, value);
  path.setAttribute("d", CHECK.map(([x, y]) => `M${x} ${y}h2v3h-2z`).join(""));
  path.setAttribute("fill", "currentColor");
  svg.append(path);
  return svg;
}

/** A finished step shows the opposite for a moment, as an e-ink screen does, and then the ink. */
function finish(line) {
  line.ariaCurrent = null;
  if (calm.matches) return void (line.className = "done");
  line.className = "turning";
  setTimeout(() => (line.className = "done"), TURNS);
}

/** What can be a step: its title while it runs, its line in the list, and where on the bar it ends. */
export const STEPS = { backup: ["Saving a backup", "Save a backup", 0.4], write: ["Writing to your reader", "Write to your reader", 0.9], check: ["Checking", "Check it", 1] };

/** `names` are those of the steps of this run, in their order, and `first` is the one it begins with. Gives the elements, and `tell(name, part)` for how far a step is, from 0 to 1. */
export function drawWork(names, first = names[0]) {
  const steps = names.map((name) => STEPS[name]), title = element("h1", {}), bar = element("progress", { max: 1, value: 0, ariaLabel: "How far it is" });
  const lines = steps.map(([, line]) => element("li", {}, drawBox(), line));
  const tell = (name, part) => {
    const now = names.indexOf(name), [says, , end] = steps[now], begin = steps[now - 1]?.[2] ?? 0;
    if (title.textContent !== says) title.textContent = says;
    bar.value = begin + (end - begin) * part;
    lines.forEach((line, i) => {
      if (i < now && line.className === "now") finish(line);
      else if (i < now && line.className !== "turning") line.className = "done";
    });
    lines[now].className = "now";
    lines[now].ariaCurrent = "step";
    lines[now].dataset.ink = Math.min(3, 1 + Math.floor(part * 3));
  };
  for (const line of lines.slice(0, names.indexOf(first))) line.className = "done";
  tell(first, 0);
  return { drawn: [title, bar, element("ol", { className: "going" }, lines), text("Your reader's screen won't change until it's done."), text("Keep the cable in and this page open.")], tell };
}

export const drawChanged = (look) => [element("h1", {}, "Your reader has changed"), text(bold("Nothing was written to it.")), text("It is not as the page saw it before."), actions(button("Look again", look, "go"))];

/** The rules have no way from what is on the reader to what the owner picked. */
export const drawNoPlan = (why, back) => [element("h1", {}, "Your reader can't be set up like this"), text(bold("Nothing was written to your reader.")), element("ul", { className: "reasons" }, element("li", {}, sentence(why))), actions(button("Back", back, "go"))];

/** Something was written, and not all of it. */
export const drawCut = (goOn, putBack) => [element("h1", {}, "The set-up was cut off"), text(bold("Your reader may not start now, and that can be fixed.")), text("Plug the cable in again and continue, on this computer."), actions(button("Continue", goOn, "go"), button("Put it back as it was", putBack))];

/** `backup` has its `name`, and `give`, which hands it out once more. */
export const drawDone = (backup) => [
  element("h1", {}, "Your reader is set up"),
  text("Unplug it and press Power. The menu opens."),
  drawWhere(backup, true),
  soft("Nothing happens? Press Reset, then Power."),
  soft("To change or undo this, come back to this page."),
];
