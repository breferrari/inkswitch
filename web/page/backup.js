// Draws the backup, and how it ends.
import { element } from "./element.js";
import { sentence } from "./sentence.js";

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const nothing = () => element("p", {}, element("b", {}, "Nothing was written to your reader."));

/** Gives the elements, and `progress(done, all)`. */
export function drawSaving() {
  const bar = element("progress", { max: 1, value: 0, ariaLabel: "How far it is" });
  return {
    drawn: [element("h1", {}, "Saving a backup"), bar, element("p", {}, "Your reader's screen won't change until it's done."), element("p", {}, "Keep the cable in and this page open.")],
    progress: (done, all) => (bar.value = done / all),
  };
}

/** Why the browser did not keep it, and what helps. */
const WHY = {
  full: "Your browser has no room for it. Free some space on your computer, then try again.",
  refused: "Your browser doesn't let the page keep files. A private window can be the reason. Open the page in a normal one.",
  differs: "What your browser kept is not what the page read. Try again.",
  failed: "Your browser couldn't keep it. Try again.",
};

export const drawNotKept = (kind, { retry, leave }) => [element("h1", {}, "The backup wasn't saved"), nothing(), element("p", {}, WHY[kind] ?? WHY.failed), actions(button("Try again", retry, "go"), button("Back", leave))];

/** Where the backup is. `give` hands the file out once more. `isKept`: whether the browser has it too. */
export const drawWhere = ({ name, give }, isKept) =>
  element("p", {}, "Your backup is ", element("a", { href: "#", onclick: (event) => (event.preventDefault(), give()) }, name), ` in your downloads. It holds your Wi-Fi passwords, so don't share it.${isKept ? " This browser keeps a copy too, until you delete it." : ""}`);

export const drawSaved = (backup, isKept, rest) => [element("h1", {}, "Your backup is saved"), drawWhere(backup, isKept), nothing(), ...rest];

/** The bytes in the page are not what the chip has. */
export const drawNoBackup = (why, rest) => [element("h1", {}, "There is no backup"), nothing(), element("ul", { className: "reasons" }, element("li", {}, sentence(why))), ...rest];

/** The small file of a backup again. */
export const drawDescription = (name, give, rest) => [
  element("h1", {}, "The description is back"),
  element("p", {}, "Your reader has exactly what is in that file. Save the description beside it, under this name:"),
  element("ul", { className: "reasons names" }, element("li", {}, element("code", {}, name))),
  actions(button("Download the description", give, "go")),
  ...rest,
];
