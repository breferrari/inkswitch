// Starts the page, and goes from step to step.
import init, { Check, Lists, models, releases } from "../rules/rules.js";
import { kept } from "../files/kept.js";
import * as library from "../reader/esptool.js";
import { md5 } from "../reader/md5.js";
import { look, lookCloser } from "../reader/look.js";
import { Seen } from "../reader/seen.js";
import { Reader } from "../reader/reader.js";
import { drawAbout } from "./about.js";
import { drawBackups } from "./backups.js";
import { titleOf } from "./board/draw.js";
import { board } from "./board/steps.js";
import { drawLooking, drawNoWay, drawReadOnly, drawStays, drawStop, drawStopped, rest } from "./connect.js";
import { DrawnReader } from "./drawn-reader.js";
import { element } from "./element.js";
import { drawConnect, drawPick } from "./pick.js";
import { fill } from "./releases.js";
import { save as backUp } from "./save.js";
import { nothing } from "./steps.js";

const ESPRESSIF = 0x303a; // the USB vendor of the chip
const place = (id) => document.getElementById(id);
const note = (...text) => element("p", { className: "note" }, ...text);

let build; // what the page is made of
let writing = null; // what writes to a reader, in a build that can
let connected = null; // the last reader, with what the steps share

/** Whether a reader is looked at, copied or written now. Then nothing leads away from that. */
const isHeld = () => Boolean(connected?.reader.isOpen && !connected.isFree);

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
  if (build.untried) writing = Object.assign({}, ...(await Promise.all([import("./goingon.js"), import("./restore.js"), import("./setup.js"), import("./writing.js")])));
  const known = releases();
  const tried = known.filter((firmware) => !firmware.nightly && firmware.seen.length), shown = [...new Set([tried.at(0), tried.at(-1)])].filter(Boolean); // for the drawn menu
  drawAbout(place("foot"), build, known.filter((firmware) => !firmware.nightly).map((firmware) => firmware.name), listKept);

  pick(models().map(plain), new DrawnReader(place("reader")), shown.map(({ name, seen }) => ({ name, version: seen.at(-1) })));
  document.documentElement.dataset.ready = "yes";
}

/** The rules give objects that lie in their own memory, and a new one at each look. */
const plain = ({ brand, name, works, why_not: why, questions, shape }) => ({ brand, name, works, why, alike: questions.map(({ model }) => model), shape: shape && drawable(shape) });
const drawable = ({ body, corner, screen, keys }) => ({ body: [...body], corner, screen: [...screen], keys: keys.map(({ role, on, place }) => ({ role, on, place: [...place] })) });

/** Also without a reader: who sold theirs can still delete what the browser kept of it. */
async function listKept() {
  const all = await kept().catch(() => []);
  return all.length ? drawBackups(all) : null;
}

/** Shows a step. A new one gets the focus, so that a screen reader reads it and the keyboard goes on from there. */
function show(drawn, isNew = true) {
  const step = place("step");
  const { id, textContent: pressed } = step.contains(document.activeElement) ? document.activeElement : {};
  step.replaceChildren(...drawn.filter((one) => one != null));
  place("home").ariaDisabled = String(isHeld());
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
      await connect(port, picked.model, drawn, { again, retry: () => plug() });
    }, () => choose(), closed));
  };
  const again = () => {
    picked = nothing();
    choose();
  };
  place("home").onclick = async (event) => {
    event.preventDefault();
    if (isHeld()) return;
    await connected?.leave();
    again();
  };
  choose(false); // The page has just loaded, so the focus stays where it is.
}

/** The port that the owner picks in the list of the browser, or `null` if they closed it. */
const ask = () => navigator.serial.requestPort({ filters: [{ usbVendorId: ESPRESSIF }] }).catch(() => null);

/** The same reader once more. If the browser knows of one alone, nobody has to pick it again. */
async function askAgain() {
  const all = (await navigator.serial.getPorts()).filter((port) => port.getInfo().usbVendorId === ESPRESSIF);
  return all.length === 1 ? all[0] : ask();
}

/** What is in the slots, in words that can be compared. */
const seen = ({ slots }) => JSON.stringify(slots.map(({ holds, name, version, sha256 }) => [holds, name, version, sha256 && [...sha256]]));

/** What each stop of the rules is on the page. */
const STOPS = { "no-answer": "unread", "lock-unread": "unread", unread: "unread", damaged: "repair", locked: "locked", newer: "newer", "other-reader": "other", "other-model": "made" };

/** What the list of the kept backups says of a slot. */
const titled = ({ holds, name, version }) => [titleOf({ whole: holds === "whole", damaged: holds === "damaged", name }), holds === "whole" ? version : null].filter(Boolean).join(" ");

/**
 * Looks at the reader, and leads to the screen with what is on it, or to what stands in the way. `resume` is what the owner said yes to before the connection ended: `chosen` for a reader that is as it was then, in the
 * words of `as`, the set-up that was `begun`, to go on with, or the `backup` to put back.
 */
async function connect(port, model, drawn, { again, retry }, resume = {}) {
  const { drawn: looking, read, slow } = drawLooking();
  const gate = writing?.closedGate() ?? null, reader = new Reader({ ...library, md5 }, port, { gate });
  /** What the steps share. `isFree`: the owner may leave at any time, because nothing is read or written now. */
  const session = (connected = { reader, gate, seen: new Seen(), model: model.name, tool: build.library, show, again, isFree: false, rest: (told) => rest(told, again) });
  session.leave = () => reader.leave();
  /** From a click of the owner to the reader connected anew. */
  const resumed = (what) => async () => {
    const port = await askAgain();
    if (!port) return;
    drawn.reading(model.shape);
    await connect(port, model, drawn, { again, retry }, what);
  };
  session.retry = resumed({});
  show(looking);
  const free = (drawing, isNew) => ((session.isFree = true), show(drawing, isNew));
  const back = async () => ((session.isFree = false), await session.leave(), again());
  /** Without a way to restore, the reader is let go at once. */
  const stop = async (kind, restore = null) => {
    if (resume.backup && restore) return restore(back);
    if (!restore) await session.leave();
    const draw = () => free(drawStop(kind, model.name, { back, retry, restore: restore && (() => ((session.isFree = false), restore(draw))) }));
    return draw();
  };
  try {
    await writing?.settled();
    const check = (session.check = new Check(model.brand, model.name)), found = await look(reader, check, slow, session.seen);
    const canRestore = Boolean(writing) && check.can_restore(), restore = (saveFirst) => (canRestore ? (back) => writing.restore(session, saveFirst, back, resume.backup) : null);
    const ways = { retry: resumed({}), goOn: (begun) => resumed({ begun })(), putBack: (backup) => resumed({ backup })() };
    const begun = (session.begun = canRestore ? await writing.find(session, resume.begun, Boolean(resume.backup)) : null);
    if (resume.begun && !begun) return free(writing.drawChanged(ways.retry));
    if (begun && !resume.backup) {
      if (resume.begun) return await writing.goOn(Object.assign(session, { done: (rows) => drawn.done(model.shape, rows) }), begun, ways);
      await reader.close().catch(() => {});
      return free(writing.drawCut(() => ways.goOn(begun), () => ways.putBack(begun.backup)));
    }
    const isPart = (!found.stop || found.stop === "damaged") && found.inkswitch === "partial";
    if (isPart || (found.stop && canRestore)) {
      // An earlier restore may have been cut off, and nobody can see that. So this reader is let go without a restart.
      session.leave = () => reader.close().then(() => false, () => false);
      return await stop(isPart ? "cut" : STOPS[found.stop], restore(null));
    }
    if (found.stop) return await stop(STOPS[found.stop]);
    const overview = await lookCloser(reader, check, read, session.seen), { slots } = overview;
    if (!slots.length || slots.some(({ holds }) => holds === "unread")) return await stop("unread");
    const lists = new Lists(model.brand, model.name);
    await fill(lists);
    check.compare(lists);
    const save = () => backUp(session);
    if (check.found().stop) {
      session.onward = (told) => [drawNoWay(), ...rest(told, again)];
      return await stop(STOPS[check.found().stop], restore(save));
    }
    // Where nothing starts, no trial ends.
    if (slots.some((slot) => slot.on_trial) && slots.some(({ holds }) => holds === "whole")) return await stop("trial");
    Object.assign(session, { stays: Boolean(writing), holds: slots.map(titled).filter(Boolean).join(" and "), suffix: slots.some(({ holds }) => holds === "damaged") ? "-damaged" : "" });
    const as = seen(overview);
    Object.assign(session, { images: build.images, free, done: (rows) => drawn.done(model.shape, rows) });
    session.onward = (told, backup) => {
      if (!writing) return [drawReadOnly(), ...rest(told, again)];
      session.backup = backup;
      return drawStays(draw, async () => show(drawStopped(await session.leave(), again)));
    };
    /** Before a restore there is nothing chosen, and only the backup is made. */
    const go = (chosen) => {
      session.isFree = false;
      drawn.reading(model.shape);
      session.retry = resumed(chosen ? { chosen, as } : {});
      return chosen && writing ? writing.setUp(session, chosen, { ...ways, back: draw, home: back, retry: session.retry }) : save();
    };
    const toRestore = restore(() => go(null));
    const draw = board({ check, overview, lists, model, drawn, show: free, stop: (now) => stop(STOPS[now.stop]), cancel: back, restore: toRestore && (() => ((session.isFree = false), drawn.reading(model.shape), toRestore(draw))), go });
    if (resume.backup && toRestore) return toRestore(draw);
    return resume.chosen && resume.as === as ? go(resume.chosen) : draw();
  } catch (error) {
    // The screen says the same for each cause, also for a mistake in the page. Only here can somebody find out which it was.
    console.error(error);
    session.leave = () => reader.leave();
    return stop("unread");
  }
}

start().catch((error) => place("step").replaceChildren(note(`The page could not start (${error?.message ?? error}). Load it again.`)));
