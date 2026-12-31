// Starts the page, and goes from step to step.
import init, { Check, Lists, models, releases } from "../rules/rules.js";
import * as library from "../reader/esptool.js";
import { md5 } from "../reader/md5.js";
import { look, lookCloser } from "../reader/look.js";
import { Reader } from "../reader/reader.js";
import { drawAbout } from "./about.js";
import { drawFound, drawLooking, drawLost, drawNoWay, drawOnward, drawOtherModel, drawPart, drawRepair, drawStays, drawStop, drawStopped, notNow, rest } from "./connect.js";
import { DrawnReader } from "./drawn-reader.js";
import { element } from "./element.js";
import { drawConnect, drawPick } from "./pick.js";
import { fill } from "./releases.js";
import { choose } from "./choose.js";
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
  const tried = known.filter((firmware) => !firmware.nightly && firmware.seen.length), shown = [...new Set([tried.at(0), tried.at(-1)])].filter(Boolean); // for the drawn menu
  drawAbout(place("foot"), build, known.filter((firmware) => !firmware.nightly).map((firmware) => firmware.name));

  pick(models().map(plain), new DrawnReader(place("reader")), shown.map(({ name, seen }) => ({ name, version: seen.at(-1) })));
  document.documentElement.dataset.ready = "yes";
}

/** The rules give objects that lie in their own memory, and a new one at each look. */
const plain = ({ brand, name, works, why_not: why, questions, shape }) => ({ brand, name, works, why, alike: questions.map(({ model }) => model), shape: shape && drawable(shape) });
const drawable = ({ body, corner, screen, keys }) => ({ body: [...body], corner, screen: [...screen], keys: keys.map(({ role, on, place }) => ({ role, on, place: [...place] })) });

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

/** The first two steps. `rows` are the firmwares in the menu of the drawn reader. */
function pick(all, drawn, rows) {
  const usual = all.find((model) => model.works)?.shape; // until a model is picked
  let picked = nothing();
  const choose = (isNew = true) => {
    const { model } = picked;
    if (model && !model.works) drawn.later(model.shape, model.name);
    else drawn.menu(model ? model.shape : usual, rows);
    show(drawPick(all, picked, turn, () => plug(), !("serial" in navigator)), isNew);
  };
  const turn = (now) => {
    picked = now;
    choose(false);
  };
  const plug = (closed = false) => {
    drawn.asleep(picked.model.shape, ["Power"]);
    show(drawConnect(picked.model, async () => {
      const port = await ask();
      if (!port) return plug(true);
      drawn.reading(picked.model.shape);
      await connect(port, picked.model, again);
    }, () => choose(), closed));
  };
  const again = () => {
    picked = nothing();
    choose();
  };
  choose(false); // The page has just loaded, so the focus stays where it is.
}

/** The port that the owner picks in the list of the browser, or `null` if they closed it. */
const ask = () => navigator.serial.requestPort({ filters: [{ usbVendorId: ESPRESSIF }] }).catch(() => null);

async function connect(port, model, again) {
  let stopped = false;
  const { drawn, tell, read } = drawLooking(model.name, () => (stopped = true));
  show(drawn);
  const gate = writing?.closedGate() ?? null, reader = new Reader({ ...library, md5 }, port, { gate });
  const leave = () => reader.leave();
  // The loader is the same for each reader, and the menu app is not.
  const images = build.images.filter((image) => !image.model || image.model === `${model.brand} ${model.name}`);
  const session = { reader, gate, images, model: model.name, tool: build.library, show, again, leave, rest: (told) => rest(told, again) };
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
  const { check, gate, reader, model, images, again, leave: restart } = session;
  const leave = async () => show(drawStopped(await restart(), again));
  const stop = async (stop) => show(drawStop(model, stop, await restart(), again));
  const setUp = (chosen, back) => writing.setUp({ reader, check, gate, backup, now: { overview, inkswitch }, images, show, restart, leave, again }, chosen, back);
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
