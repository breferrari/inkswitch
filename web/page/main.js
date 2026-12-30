// Starts the page, and goes from step to step.
import init, { Check, Lists, models, releases } from "../rules/rules.js";
import * as library from "../reader/esptool.js";
import { md5 } from "../reader/md5.js";
import { look, lookCloser } from "../reader/look.js";
import { Reader } from "../reader/reader.js";
import { drawAbout } from "./about.js";
import { drawFound, drawLooking, drawLost, drawNoWay, drawOnward, drawOtherModel, drawPart, drawRepair, drawStays, drawStop, drawStopped, notNow, rest } from "./connect.js";
import { drawReader } from "./drawn-reader.js";
import { element } from "./element.js";
import { drawPick, drawQuestion } from "./pick.js";
import { fill } from "./releases.js";
import { choose } from "./choose.js";
import { COMMAND_LINE } from "./links.js";
import { save } from "./save.js";
import { nothing } from "./steps.js";

const ESPRESSIF = 0x303a; // the USB vendor of the chip
const place = (id) => document.getElementById(id);
const note = (...text) => element("p", { className: "note" }, ...text);

let build; // what the page is made of
let writing = null; // what writes to a reader, in a build that can

async function start() {
  // A page around this one could lay something over the button of the yes. The policy cannot forbid it from inside the page.
  if (window.top !== window) {
    place("step").replaceChildren(note("This page does nothing inside another page. ", element("a", { href: location.href, target: "_top" }, "Open it alone")));
    return;
  }
  // A file that misses its place would be opened by the browser, and the page with all that it knows would be gone.
  for (const kind of ["dragover", "drop"]) window.addEventListener(kind, (event) => event.preventDefault());
  build = JSON.parse(place("build").textContent);
  await init({ module_or_path: await fetch(new URL("../rules/rules_bg.wasm", import.meta.url), { integrity: build.rules }) });
  if (build.untried) writing = Object.assign({}, ...(await Promise.all([import("./restore.js"), import("./setup.js"), import("./writing.js")])));
  const known = releases();
  const shown = known.filter((firmware) => !firmware.nightly && firmware.seen.length).slice(0, 2);
  drawReader(place("reader"), shown.map(({ name, seen }) => ({ name, version: seen.at(-1) })));
  drawAbout(place("foot"), build, known.filter((firmware) => !firmware.nightly).map((firmware) => firmware.name));

  if ("serial" in navigator) pick(models().map(plain));
  else place("step").replaceChildren(note("This browser cannot talk to a reader. Use Chrome, Edge or Firefox on a computer, or the ", element("a", { href: COMMAND_LINE }, "command line"), "."));
  document.documentElement.dataset.ready = "yes";
}

/** The rules give objects that lie in their own memory, and a new one at each look. */
const plain = ({ brand, name, works, why_not: why, questions }) => ({ brand, name, works, why, questions: questions.map(({ model, text }) => ({ model, text })) });

/** Shows a step. A new one gets the focus, so that a screen reader reads it and the keyboard goes on from there. */
function show(drawn, isNew = true) {
  const step = place("step");
  const { id, textContent: pressed } = step.contains(document.activeElement) ? document.activeElement : {};
  step.replaceChildren(...drawn.filter((one) => one != null));
  if (!isNew) {
    ((id && document.getElementById(id)) || [...step.querySelectorAll("button")].find((button) => button.textContent === pressed))?.focus(); // two may have the same words
    return;
  }
  const title = step.querySelector("h1");
  title.tabIndex = -1;
  title.focus({ preventScroll: true });
  title.scrollIntoView({ block: "nearest" });
}

function pick(all) {
  let picked = nothing();
  const after = (draw) => (now) => {
    picked = now;
    draw(false);
  };
  const choose = (isNew = true) => show(drawPick(all, picked, after(choose), question), isNew);
  const question = (isNew = true) => show(drawQuestion(all, picked, after(question), () => choose(), () => connect(picked.model, again)), isNew);
  const again = () => {
    picked = nothing();
    choose();
  };
  choose(false); // The page has just loaded, so the focus stays where it is.
}

async function connect(model, again) {
  let port;
  try {
    port = await navigator.serial.requestPort({ filters: [{ usbVendorId: ESPRESSIF }] });
  } catch {
    return; // The browser's list was closed. The step stays as it is.
  }
  let stopped = false;
  const { drawn, tell, read } = drawLooking(model.name, () => (stopped = true));
  show(drawn);
  const gate = writing?.closedGate() ?? null, reader = new Reader({ ...library, md5 }, port, { gate });
  const leave = () => reader.leave();
  const session = { reader, gate, model: model.name, tool: build.library, show, again, leave, rest: (told) => rest(told, again) };
  const stopIt = async () => show(drawStopped(await leave(), again));
  let result; // how to draw the end, once it is known whether the reader took its restart
  try {
    await writing?.settled();
    const check = (session.check = new Check(model.brand, model.name)), found = await look(reader, check);
    const canRestore = writing && check.can_restore(), restore = (saveFirst) => (canRestore ? () => writing.restore(session, saveFirst) : null);
    if (found.stop && canRestore) return show(drawRepair(model.name, found, { restore: restore(null), leave: async () => (await reader.close().catch(() => {}), show(drawStop(model.name, found, false, again))) }));
    if (found.stop) result = (told) => drawStop(model.name, found, told, again);
    else {
      const progress = (...how) => {
        if (stopped) throw new Error("stopped");
        read(...how);
      };
      const overview = await lookCloser(reader, check, progress), stop = await compare(model, check, overview, tell);
      if (!stop.stop) {
        const { lists } = stop, isPart = found.inkswitch === "partial";
        const isDamaged = overview.slots.some(({ holds }) => holds === "damaged");
        const go = (told) => choose({ check, overview, lists, model: model.name, show, stop: (stop) => show(drawStop(model.name, stop, told, again)), rest: () => rest(told, again) });
        Object.assign(session, { stays: Boolean(writing) && !isPart, suffix: isPart || isDamaged ? "-damaged" : "" });
        session.onward = (told, backup) => (backup ? drawStays(() => staying(session, { overview, lists, backup, inkswitch: found.inkswitch }), stopIt) : [isPart ? drawPart() : drawOnward(() => go(told)), ...rest(told, again)]);
        const next = { save: () => save(session), restore: restore(() => save(session)), leave: stopIt };
        return show(drawFound(model.name, found, overview, stop.checked, next));
      }
      if (stop.stop === "other-model") {
        session.onward = (told) => [drawNoWay(), ...rest(told, again)];
        const leaving = async () => show(drawStop(model.name, stop, await leave(), again));
        return show(drawOtherModel(model.name, stop, { save: () => save(session), restore: restore(() => save(session)), leave: leaving }));
      }
      result = (told) => drawStop(model.name, stop, told, again);
    }
  } catch (error) {
    result = (told) => (stopped ? drawStopped(told, again) : drawLost(error.message, told, again));
  }
  show(result(await leave()));
}

/** The choice, and the set-up after it, with the reader still connected. So each step before the yes can let go of it. */
function staying(session, { overview, lists, backup, inkswitch }) {
  const { check, gate, reader, model, again, leave: restart } = session;
  const leave = async () => show(drawStopped(await restart(), again));
  const stop = async (stop) => show(drawStop(model, stop, await restart(), again));
  const setUp = (chosen, back) => writing.setUp({ reader, check, gate, backup, now: { overview, inkswitch }, images: build.images, show, restart, leave, again }, chosen, back);
  const withLeave = (drawn, isNew) => show([...drawn, element("div", { className: "actions" }, notNow(leave))], isNew);
  choose({ check, overview, lists, model, show: withLeave, stop, setUp, rest: () => [] });
}

/** What GitHub's lists say of the firmwares. Gives a stop, or whether the lists came. */
async function compare(model, check, overview, tell) {
  // The start of the flash was read before, so this does not happen. If it did, an empty list would say nothing.
  if (!overview.slots.length) return { stop: "damaged", reasons: [] };
  const lists = new Lists(model.brand, model.name);
  tell("Asking GitHub which files were made for other models.");
  const checked = await fill(lists);
  check.compare(lists);
  const found = check.found();
  return found.stop ? found : { checked, lists };
}

start().catch((error) => place("step").replaceChildren(note(`The page could not start (${error?.message ?? error}). Load it again.`)));
