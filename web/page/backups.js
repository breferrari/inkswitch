// Draws the backups that the browser keeps: what each one is, and its Delete, which can be taken back while the row is on the screen.
import { forget, keep, take } from "../files/kept.js";
import { quiet } from "./board/draw.js";
import { element } from "./element.js";

const day = new Intl.DateTimeFormat("en-GB", { dateStyle: "long" }), time = new Intl.DateTimeFormat("en-GB", { timeStyle: "short" });

/** A row for each. `first` gives what stands before Delete, for the id of a backup, or null. */
export const drawBackups = (all, first = () => null) => element("ul", { className: "kept" }, all.map((one) => drawRow(one, first)));

function drawRow({ at, holds, name, description, isOther, ...one }, first) {
  const row = element("li"), said = element("span", {}, at ? `${day.format(at)}, ${time.format(at)}` : "A backup", element("small", {}, holds ?? ""));
  let { id } = one;
  const there = () => row.replaceChildren(...[said, first(id, isOther), quiet("Delete", once(remove))].filter(Boolean));
  // The files are gone at once. Only this page still has the bytes, until the row goes.
  async function remove() {
    const was = await take(id).catch(() => null);
    await forget(id);
    const back = async () => {
      try {
        id = await keep(was.flash, description, { at, holds, name });
      } catch {
        return gone("Your browser couldn't keep it.");
      }
      there();
      row.querySelector("a").focus();
    };
    gone(was && quiet("Undo", once(back)));
    row.querySelector("a")?.focus();
  }
  const gone = (more) => row.replaceChildren(element("span", { role: "status" }, "Deleted. ", more ?? ""));
  there();
  return row;
}

/** A second click while the first is at work does nothing. After one that failed, the next counts again. */
function once(work) {
  let isBusy = false;
  return async () => {
    if (isBusy) return;
    isBusy = true;
    await work().catch(() => {});
    isBusy = false;
  };
}
