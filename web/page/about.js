// What the page says of itself: who made it, its version, and the loader and the menu app that it carries.
import { element } from "./element.js";

const SOURCE = "https://github.com/breferrari/inkswitch";
const link = (href, text, more = {}) => element("a", { href, ...more }, text);
const at = (file) => new URL(`../${file}`, import.meta.url).href;

/** `build` is what build.mjs wrote into the page, `firmwares` the names of the known ones. `list` gives the kept backups as an element, or null, each time that this is opened. */
export function drawAbout(place, build, firmwares, list = () => null) {
  let backups = [];
  const look = async ({ target }) => {
    if (!target.open) return;
    const all = await list();
    for (const old of backups) old.remove();
    backups = all ? row("Backups kept in this browser", all) : [];
    target.querySelector("dl").append(...backups);
  };
  place.classList.add("signed");
  place.replaceChildren(
    element("div", {},
      element("p", {}, "© 2026 ", link("https://brennoferrari.com", "Brenno Ferrari")),
      element("nav", { ariaLabel: "The author and the license" }, link("https://github.com/breferrari", "GitHub"), element("span", {}, "Open source, ", link(`${SOURCE}/blob/main/LICENSE`, "MIT license")))),
    element("p", {}, `${new Intl.ListFormat("en").format(firmwares)} are separate projects, not part of inkswitch. Their names belong to their owners.`),
    element("details", { ontoggle: look }, element("summary", {}, "About this version"),
      element("dl", {},
        ...row("Version", `${build.version}, `, link(`${SOURCE}/commit/${build.commit}`, build.commit.slice(0, 10)), build.changed || build.trial || build.untried ? " (a trial build)" : ""),
        ...build.images.flatMap(({ title, file, sha256 }) => row(title, link(at(file), "Download", { download: file }), element("code", {}, sha256))),
        ...row("Licenses", link(at("reader/LICENSES.txt"), "esptool-js"), ", ", link(at("fonts/literata-OFL.txt"), "Literata"), ", ", link(at("fonts/spleen-LICENSE.txt"), "Spleen")))),
  );
}

const row = (name, ...what) => [element("dt", {}, name), element("dd", {}, ...what)];
