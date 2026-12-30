// Draws the set-up of both slots.
import { rest } from "./connect.js";
import { element } from "./element.js";
import { drawOverview, drawSlots, slotName } from "./overview.js";
import { sentence } from "./sentence.js";

const button = (text, onclick, className = "alt") => element("button", { type: "button", className, onclick }, text);
const actions = (...all) => element("div", { className: "actions" }, all);
const text = (...all) => element("p", {}, all);
const bold = (words) => element("b", {}, words);
const items = (all) => element("ul", { className: "reasons" }, all.map((one) => element("li", {}, one)));
const codes = (all) => element("ul", { className: "reasons names" }, all.map((name) => element("li", {}, element("code", {}, name))));
const Slot = (number) => `${number ? "Second" : "First"} slot`;
const NOTHING = bold("Nothing was written to your reader.");
const UNNAMED = "A firmware that doesn't say its name";

export function drawNames(titles, names, { next, back, leave }, said) {
  const fields = titles.map((title, i) => title && element("input", { type: "text", className: "name", id: `name-${i}`, value: names[i], maxLength: 32, autocomplete: "off", spellcheck: false }));
  const form = element(
    "form",
    { className: "yes", onsubmit: (event) => (event.preventDefault(), next(fields.map((field) => field?.value.trim() ?? ""))) },
    fields.flatMap((field, i) => field && [element("label", { htmlFor: field.id }, `${Slot(i)}: ${titles[i]}`), element("br"), field, element("br")]),
    actions(element("button", { type: "submit", className: "go" }, "Show me the list"), button("Back", back), button("Not now", leave)),
  );
  return [
    element("h1", {}, "The files fit your reader"),
    text("The boot menu shows each firmware by a name. You can change it here."),
    said ? element("p", { className: "note", role: "status" }, sentence(said)) : null,
    form,
  ];
}

export const drawNoList = (why, { back, leave }) => [element("h1", {}, "Your reader can't be set up like this"), text(NOTHING), items([sentence(why)]), actions(button("Back", back), button("Not now", leave))];

/** How far a firmware was tried with inkswitch. */
const TRIED = {
  reader: "This very file was tried with inkswitch on a reader.",
  emulator: "This very file was tried with inkswitch in an emulator, and not on a reader.",
  "version-reader": "Another file of this version was tried with inkswitch on a reader. This one was not.",
  "version-emulator": "Another file of this version was tried with inkswitch in an emulator. This one was not.",
  newer: "It is newer than the versions that were tried with inkswitch.",
  never: "This version was not tried with inkswitch.",
  unknown: "It doesn't say enough of itself, so the page can't tell whether it was tried with inkswitch.",
};
const COMES = { new: "It is new.", stays: "It stays.", moves: "It moves here from the other slot, so that something can start while the rest is written." };
const KEEPS = {
  yes: "By its build it keeps to the read-only mark, so it should refuse its own updates from now on.",
  no: "It doesn't know the read-only mark, so its own update may still replace the other firmware. Don't use that update.",
  unknown: "The page can't tell whether it keeps to the read-only mark. Don't let it update itself.",
};
const FROM = { reader: "seen on a reader", emulator: "seen in an emulator", source: "read in their source, and not tried" };

function drawFirmware(after, i, apart) {
  if (!after.name) return null;
  const { name, comes, tried, version, older_than: olderThan, update, keeps, has_hash: hasHash } = after;
  return [
    element("h2", {}, name),
    items(
      [
        `${Slot(i)}. ${COMES[comes]}`,
        TRIED[tried],
        olderThan && `${version} is older than ${olderThan}. If a newer one was used with this reader or its card, it may not read what that one saved. No try showed that it does.`,
        apart && KEEPS[keeps],
        update && `Its own update: ${update}`,
        !hasHash && "The file has no hash in it, so some damage would not be noticed.",
      ].filter(Boolean),
    ),
  ];
}

const steps = ({ from, to }) => (from === to ? `In step ${from}` : `In steps ${from} to ${to}`);

/** What a cut in these writes leaves. */
function drawCut({ from, to, slot, name, standing, nothing, doubtful }) {
  const at = steps({ from, to }), called = name ?? "a firmware that doesn't say its name";
  if (nothing) return `${at}, nothing starts until the backup is back over USB.`;
  const is = {
    runs: "the one that starts now",
    copied: "the one that starts now, in its new place",
    before: "the one that started before, so it may not read what a later one saved",
    unnamed: "it is there already, and nothing says that it ever started on this reader",
    new: "it is new, and never started on this reader",
  }[standing];
  return `${at}, ${called} starts from the ${slotName(slot)} slot: ${is}.${doubtful ? " It was not seen to work with inkswitch, so its screen may stay as it is." : ""}`;
}

/** `now` has the overview of the reader as it is, and whether inkswitch is on it. `sets` is what the rules say of the list, and `files` are the names of the backup. */
export function drawList(now, sets, files, { go, back, leave }) {
  const { overview, after, start, goes, damaged, comes, table, apart, pair, shared, cuts } = sets;
  const typed = element("input", { type: "text", id: "yes", autocomplete: "off", autocapitalize: "none", spellcheck: false });
  const form = element(
    "form",
    { className: "yes", onsubmit: (event) => (event.preventDefault(), go(typed.value)) },
    element("label", { htmlFor: "yes" }, "Type yes to write all of this to your reader "),
    typed,
    actions(element("button", { type: "submit", className: "go" }, "Set up my reader"), button("Back", back), button("Not now", leave)),
  );
  const replaced = comes ? "The loader and the partition table are replaced, and the boot menu gets the end of the second slot." : table ? "The partition table is written, as the last step. The loader stays." : "The loader and the partition table stay.";
  const two = after.every(({ name }) => name);
  return [
    element("h1", {}, "This is what your reader gets"),
    element("h2", {}, "Now"),
    drawSlots(now.overview, now.inkswitch),
    element("h2", {}, "Afterwards"),
    ...drawOverview(overview, "whole", { read: false }),
    text(bold("Nothing is written before you say yes. "), "Then all of this is done in one go."),
    element("h2", {}, "What changes"),
    items(
      [
        comes && "inkswitch comes with it. The boot menu opens after a full power cycle or a reset, and not after sleep.",
        `The menu begins on ${after[start].name}. You choose there.`,
        ...goes.map((name) => `${name || UNNAMED} goes. Afterwards it is only in your backup.`),
        ...damaged.map((slot) => `What is in the ${slotName(slot)} slot now is no whole firmware. It may be written over, and is then only in your backup.`),
        replaced,
        apart && "Both slots are marked as read-only, so that no firmware puts its own update over the other one. To update one, come back with its new file and let that replace it.",
        pair === "one" && "Both are versions of the same firmware, so the slots are not marked as read-only. Its own update replaces the other version.",
        pair === "unsaid" && "The page can't tell whether they are two versions of one firmware, so it takes them for two.",
        "The set-up itself changes none of your settings, your Wi-Fi networks or the card.",
      ].filter(Boolean),
    ),
    ...after.flatMap((one, i) => drawFirmware(one, i, apart)).filter(Boolean),
    two ? element("h2", {}, "What the two share") : null,
    two
      ? shared
        ? items([`On the reader: ${shared.flash} (${FROM[shared.flash_from]})`, `On the card: ${shared.card} (${FROM[shared.card_from]})`])
        : text("Both keep what they save in the same places, on the reader and on the card. Nobody looked at what these two versions do to each other. One may change what the other saved, such as passwords, settings or your page in a book. Your books stay.")
      : null,
    element("h2", {}, "If it is cut off"),
    text("Your backup brings your reader back to how it is now. Keep its two files at hand until the end:"),
    codes(files),
    element("details", {}, element("summary", {}, "What starts if it is cut off, step by step"), items(cuts.map(drawCut))),
    text("It takes a few minutes. Leave the cable in, keep this page in front, and keep your computer awake."),
    form,
  ];
}

/** Gives the elements, and `tell(next)` for each thing that the rules ask. */
export function drawSetting() {
  const now = element("p", { role: "status" }, "Making sure that your reader is as it was when you saved it.");
  const say = (words) => now.textContent === words || (now.textContent = words);
  const bar = element("progress", { max: 1, value: 0, "aria-label": "How much of the list is done" });
  const tell = ({ number, of, done, all }) => {
    if (!number) return;
    bar.value = (number - 1 + (all ? done / all : 0)) / of;
    say(`Step ${number} of ${of}. Your reader's own chip checks each one.`);
  };
  return { drawn: [element("h1", {}, "Setting up your reader"), now, bar, element("p", { className: "soft" }, "Leave the cable in, and don't close this page.")], tell };
}

/** `end` is the end that the rules gave. `goes` are the firmwares that are only in the backup now. */
export function drawEnd({ kind, state, why }, { files, goes }, told, again) {
  const reasons = why ? items([sentence(why)]) : null;
  if (kind === "done") {
    return [
      element("h1", {}, "Your reader is set up"),
      text("Its own chip compared all that was written. At the next start the boot menu opens, and you choose there."),
      text(goes.length ? "What went is in your backup now, and nowhere else. Keep both files:" : "Keep both files of your backup. They bring your reader back to how it was:"),
      codes(files),
      ...rest(told, again),
    ];
  }
  if (state === "untouched") return [element("h1", {}, "Nothing was set up"), text(NOTHING), reasons, ...rest(told, again)];
  return [
    element("h1", {}, "The set-up was cut off"),
    text(bold(state === "starts" ? "Not all of it is written. " : "Your reader may not start now. That can be mended. "), "Your backup brings your reader back to how it was."),
    reasons,
    text("Leave the reader on the cable, or plug it in again. Then start again, connect, choose to restore a backup, and give these two files:"),
    codes(files),
    text("Do it before you use your reader. It stays awake, and with an empty battery it turns off."),
    element("p", { className: "soft" }, "Only if the page then says that the connection ended, or your browser doesn't list the reader: take the cable off, press Power, and plug it in again at once. Don't use what starts. Connect, and give the two files."),
    actions(button("Start again", again, "go")),
  ];
}
