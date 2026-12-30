// Draws the restore of a backup.
import { chooser } from "./backup.js";
import { rest } from "./connect.js";
import { element } from "./element.js";
import { COMMAND_LINE } from "./links.js";
import { drawOverview } from "./overview.js";
import { sentence } from "./sentence.js";

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const FROZEN = "Your reader seems frozen now: its screen stays as it is, and its keys do nothing until you start it by hand.";
const DONT_USE = "Don't use your reader until the restore has ended. A firmware that starts in between would work with settings that don't belong to it, and could change files on the card.";

export function drawGive(model, { take, leave }, said) {
  return [
    element("h1", {}, "Restore a backup"),
    element("p", {}, `Give both files of a backup of this ${model}: the large one that ends in .bin, and the small one that ends in .toml. The page only reads them, and nothing leaves your computer.`),
    said ? element("p", { className: "note", role: "status" }, said) : null,
    chooser("Both files", true, take),
    element("p", { className: "soft" }, "Nothing is written before you say yes. Your reader stays awake while it waits, and that uses its battery."),
    actions(button("Not now", leave)),
  ];
}

export function drawPlan({ date, otherModel, overview, inkswitch, doubts, model }, { saveFirst, leave, go }) {
  const typed = element("input", { type: "text", id: "yes", autocomplete: "off", autocapitalize: "none", spellcheck: false });
  const form = element(
    "form",
    { className: "yes", onsubmit: (event) => (event.preventDefault(), go(typed.value)) },
    element("label", { htmlFor: "yes" }, "Type yes to write this backup to your reader "),
    typed,
    element("div", { className: "actions" }, element("button", { type: "submit", className: "go" }, "Restore"), button("Not now", leave)),
  );
  return [
    element("h1", {}, "This is what your reader gets"),
    element("p", {}, `The backup from ${date} is whole. All of your reader is replaced with it.`),
    otherModel ? element("p", { className: "note" }, `Its description says ${otherModel}, and you picked the ${model}. The page still checks that it is from this very reader before it writes.`) : null,
    ...(overview ? drawOverview(overview, inkswitch, { read: false }) : [element("p", { className: "note" }, "The page can't show what is in it.")]),
    doubts.length ? element("ul", { className: "reasons" }, doubts.map((doubt) => element("li", {}, sentence(doubt)))) : null,
    element("p", {}, element("b", {}, `What came to your reader since ${date} is gone afterwards: `), "firmwares, settings, Wi-Fi networks, and what a firmware keeps about your books. The card stays as it is."),
    saveFirst ? element("p", {}, "Do you want to keep that? Save a backup of your reader as it is now, and then come back.") : null,
    saveFirst ? actions(button("Save a backup first", saveFirst)) : null,
    element("p", {}, `It takes some minutes. Leave the cable in and keep your computer awake. ${DONT_USE}`),
    element("p", {}, "If it is cut off, your reader may not start. Then open this page again and give it the same two files. It goes on where it stopped, as often as it takes."),
    form,
  ];
}

/** Gives the elements, and `tell(next)` for each thing that the rules ask. */
export function drawRestoring() {
  const now = element("p", { role: "status" }, "Making sure that this backup is from your reader.");
  const say = (text) => now.textContent === text || (now.textContent = text);
  const bar = element("progress", { max: 1, value: 0, "aria-label": "How much is as in the backup" });
  const tell = ({ kind, number, of }) => {
    if (number) {
      bar.value = (number - 1) / of; // The piece itself counts once the chip agreed.
      say("Writing your backup. What is right already is left as it is.");
    } else if (kind === "compare") {
      bar.value = 1;
      say("All is written. Your reader now adds up everything on it once more, to compare. That takes a moment, and nothing moves meanwhile.");
    }
  };
  return { drawn: [element("h1", {}, "Restoring your backup"), now, bar, element("p", { className: "soft" }, "Leave the cable in, and don't close this page.")], tell };
}

/** `end` is the end that the rules gave. */
export function drawEnd({ kind, state, why, failed }, told, again) {
  const reasons = why ? element("ul", { className: "reasons" }, element("li", {}, sentence(why))) : null;
  if (kind === "done") return [element("h1", {}, "Your backup is back"), element("p", {}, "Your reader has everything that is in it. Its own chip compared all of it."), ...rest(told, again)];
  if (state === "untouched") {
    return [
      element("h1", {}, "Nothing was restored"),
      element("p", {}, element("b", {}, "This time nothing was written to your reader.")),
      reasons,
      element("p", {}, "Was an earlier restore cut off? Then don't use your reader yet: start again, and give the same two files."),
      failed ? element("p", {}, "If it stops here again, the ", element("a", { href: COMMAND_LINE }, "command line"), " can restore the same two files.") : null,
      element("p", {}, FROZEN),
      ...rest(told, again),
    ];
  }
  return [
    element("h1", {}, "The restore was cut off"),
    element("p", {}, element("b", {}, "Your reader may not start now. That can be mended.")),
    reasons,
    element("p", {}, "Leave the reader on the cable, or plug it in again. Then start again, connect, and give the same two files. The page writes what is still missing. Do it soon: your reader stays awake, and with an empty battery it turns off and may start by itself later."),
    element("p", {}, DONT_USE),
    element("p", { className: "soft" }, "Only if the page then says that the connection ended, or your browser doesn't list the reader: take the cable off, press Power, and plug it in again at once. Don't use what starts. Connect, and give the two files."),
    actions(button("Start again", again, "go")),
  ];
}
