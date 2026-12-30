// Draws the step that saves a backup.
import { element } from "./element.js";
import { sentence } from "./sentence.js";

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const names = (all) => element("ul", { className: "reasons names" }, all.map((name) => element("li", {}, element("code", {}, name))));

const PRIVATE = "The backup is private. It holds everything on your reader, with your Wi-Fi networks and their passwords. This page has no way to send it.";
const COPIED = {
  folder: "Some folders are copied to an online service by your computer, often Documents or the desktop, so choose one that isn't.",
  downloads: "If your computer copies that folder to an online service, move them out of it afterwards.",
};
const BOTH = "It is two files, and a restore needs both.";
const AWAKE = "Your reader stays awake while it waits, and that uses its battery.";
const RESTARTS = "It restarts once all of it is read, before the files are written. Not now restarts it too.";
const STAYS = "It stays connected afterwards, for the set-up, and seems frozen meanwhile. Not now restarts it at any time. If you close this page, take the cable off and press Power. If its screen stays as it is, press Reset and then Power.";

/** What went wrong with a folder, and what to do. */
const WRONG = {
  closed: "No folder was chosen.",
  refused: "The browser or your computer didn't let the page write there. Some folders can't be used, such as the desktop or Documents itself. A new folder inside them works.",
  full: "The disk is full.",
  differs: "What the disk gave back is not what the page wrote.",
  failed: "The files could not be written.",
};

/** Before the read. `pick` is null in a browser that gives no folder. */
export function drawWhere({ pick, download, lost, leave, stays }, wrong) {
  return [
    element("h1", {}, "Save a backup"),
    wrong ? element("p", { className: "note", role: "status" }, `${WRONG[wrong]} Nothing was read yet.`) : null,
    element("p", {}, `The page reads all of your reader and keeps it on your computer. That takes a few minutes. ${BOTH}`),
    element("p", {}, pick ? `${PRIVATE} ${COPIED.folder}` : PRIVATE),
    pick ? element("p", {}, "Once you chose a folder, your browser asks whether this page may edit files there. The page needs that to save the two files and to read them again.") : element("p", {}, `Your browser saves the two files as downloads. They will most likely be in your downloads folder. ${COPIED.downloads} The page then asks you to give them back once, so that it can check them.`),
    element("p", { className: "soft" }, `${AWAKE} ${stays ? STAYS : RESTARTS}`),
    actions(pick ? button("Choose a folder", pick, "go") : null, button(pick ? "Download instead" : "Read my reader", download, pick ? "alt" : "go"), button("Not now", leave)),
    element("details", {}, element("summary", {}, "I have a backup without its description"), drawLostFile(lost)),
  ];
}

function drawLostFile(lost) {
  return [
    element("p", {}, "Give the large file, the one that ends in .bin. The page makes the small one again if your reader still has exactly the same on it. That is only so until you use the reader again, so do it now."),
    chooser("The large file of the backup", false, lost),
  ];
}

export const chooser = (label, multiple, take) => element("label", { className: "file" }, `${label} `, element("input", { type: "file", multiple, onchange: ({ target }) => target.files.length && take(target.files) }));

/** Gives the elements, `progress(done, all)`, and `checking()` for the wait after the bar is full. */
export function drawReading(stop) {
  const now = element("p", { role: "status" }, "Reading everything on your reader.");
  const bar = element("progress", { max: 1, value: 0, "aria-label": "How much is read" });
  const end = button("Stop", () => ((end.disabled = true), stop()));
  return {
    drawn: [element("h1", {}, "Saving a backup"), now, bar, element("p", { className: "soft" }, "This takes a few minutes. Keep the cable plugged in. The page only reads, and it makes no file before all of it is checked."), actions(end)],
    progress: (done, all) => (bar.value = done / all),
    checking() {
      now.textContent = "All is read. Your reader now adds up everything on it once more, to compare. That takes a moment, and nothing moves meanwhile.";
      end.disabled = true;
    },
  };
}

export function drawComparing() {
  return [element("h1", {}, "Comparing your backup"), element("p", { role: "status" }, "Your reader adds up everything on it, to compare it with the file. That takes a moment, and nothing moves meanwhile.")];
}

export function drawWriting() {
  return [element("h1", {}, "Saving a backup"), element("p", { role: "status" }, "Writing the two files, and reading them again.")];
}

/** `left` has `{ where, files }` for each place in which this run put something that is no backup. */
export const drawLeft = (left) => left.flatMap(({ where, files }) => [element("p", {}, `Delete what was left in ${where}. It is no backup, and it may hold everything on your reader, passwords too:`), names(files)]);

/** The read is done and the bytes are still in the page, so the reader is not needed for another try. */
export function drawNotSaved({ kind, message }, left, { pick, download, leave }) {
  return [
    element("h1", {}, "Not saved yet"),
    element("p", {}, `${WRONG[kind]} There is no backup yet. The page still has what it read, so you can try again without the reader.`),
    message ? element("ul", { className: "reasons" }, element("li", {}, sentence(message))) : null,
    ...drawLeft(left),
    actions(button("Choose another folder", pick, "go"), button("Download instead", download), button("Stop without a backup", leave)),
  ];
}

/** `files` are the two names, and `give(i)` downloads one. `said` is why what came back does not count. */
export function drawDownloads(files, give, take, leave, said) {
  return [
    element("h1", {}, "Not saved yet"),
    element("p", {}, "Download both files. Then give them back once, so that the page can check what your computer saved."),
    actions(button("Download the backup", () => give(0), "go"), button("Download its description", () => give(1), "go")),
    names(files),
    element("p", {}, "They are most likely in your downloads folder. Your browser may have changed a name, and that's fine."),
    said ? element("p", { className: "note", role: "status" }, said) : null,
    chooser("Both files", true, take),
    actions(button("Stop without a backup", leave)),
  ];
}

/** `rename` is the name that the small file needs to be found beside the large one, if a browser gave one of them another. */
export function drawSaved(files, folder, rest, { left, rename }) {
  return [
    element("h1", {}, "Your backup is saved"),
    element("p", {}, folder ? `Both files are in the folder ${folder}. The page read them again, and they are the same as on your reader.` : "The page checked both files, and they are the same as on your reader."),
    names(files),
    rename ? element("p", { className: "note" }, "Your browser changed a name. Rename the small file to ", element("code", {}, rename), ", so that inkswitch on the command line finds it beside the large one.") : null,
    element("p", {}, "Keep both. They bring your reader back to how it is today. Share neither: they hold your Wi-Fi passwords."),
    ...drawLeft(left),
    element("p", {}, element("b", {}, "Nothing was written to your reader.")),
    ...rest,
  ];
}

/** The bytes in the page are not what the chip has, or the reader did not give all. */
export function drawNoBackup(why, rest) {
  return [element("h1", {}, "There is no backup"), element("p", {}, "The page made no file. ", element("b", {}, "Nothing was written to your reader.")), element("ul", { className: "reasons" }, element("li", {}, sentence(why))), ...rest];
}

export function drawDescription(name, give, rest) {
  return [
    element("h1", {}, "The description is back"),
    element("p", {}, "Your reader has exactly what is in that file. Save the description beside it, under this name:"),
    names([name]),
    actions(button("Download the description", give, "go")),
    ...rest,
  ];
}
