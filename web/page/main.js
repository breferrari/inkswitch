// Starts the page.
import init, { models, releases } from "../rules/rules.js";
import { drawAbout } from "./about.js";
import { drawReader } from "./drawn-reader.js";
import { element } from "./element.js";

const COMMAND_LINE = "https://github.com/breferrari/inkswitch#readme";
const place = (id) => document.getElementById(id);
const note = (...text) => element("p", { className: "note" }, ...text);

async function start() {
  // A page around this one could lay something over the button of the yes. The policy cannot forbid it from inside the page.
  if (window.top !== window) {
    place("step").replaceChildren(note("This page does nothing inside another page. ", element("a", { href: location.href, target: "_top" }, "Open it alone")));
    return;
  }
  const build = JSON.parse(place("build").textContent);
  await init({ module_or_path: await fetch(new URL("../rules/rules_bg.wasm", import.meta.url), { integrity: build.rules }) });
  const known = releases();
  const shown = known.filter((firmware) => !firmware.nightly && firmware.seen.length).slice(0, 2);
  drawReader(place("reader"), shown.map(({ name, seen }) => ({ name, version: seen.at(-1) })));
  drawAbout(place("foot"), build, known.filter((firmware) => !firmware.nightly).map((firmware) => firmware.name));

  const works = models().filter((model) => model.works).map((model) => `${model.brand} ${model.name}`);
  const commandLine = element("a", { href: COMMAND_LINE }, "command line");
  place("step").replaceChildren(
    "serial" in navigator
      ? note(`This page cannot connect to a reader yet. The `, commandLine, ` can, for the ${works.join(" and the ")}.`)
      : note("This browser cannot talk to a reader. Use Chrome, Edge or Firefox on a computer, or the ", commandLine, "."),
  );
  document.documentElement.dataset.ready = "yes";
}

start().catch((error) => place("step").replaceChildren(note(`The page could not start (${error?.message ?? error}). Load it again.`)));
