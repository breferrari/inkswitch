// What the page says of itself: its version, and the loader and the menu app that it carries.
import { element } from "./element.js";

const SOURCE = "https://github.com/breferrari/inkswitch";

/** `build` is what build.mjs wrote into the page, `firmwares` the names of the known ones. */
export function drawAbout(place, build, firmwares) {
  const commit = element("a", { href: `${SOURCE}/commit/${build.commit}` }, build.commit.slice(0, 10));
  const kind = [build.changed ? ", with changes that are not in it" : "", build.trial ? ", with a loader and a menu app of another commit" : "", build.untried ? ". It can write to a reader in ways that nobody tried on a real one yet." : ""];
  place.replaceChildren(
    element("p", {}, `${listed(firmwares)} are separate projects, not part of inkswitch. Names and logos belong to their owners.`),
    element("p", {}, `inkswitch ${build.version}, commit `, commit, ...kind),
    element("p", {}, "It talks to the reader through esptool-js by Espressif. ", element("a", { href: new URL("../reader/LICENSES.txt", import.meta.url).href }, "Licences"), "."),
    ...build.images.map(({ title, file, sha256 }) =>
      element("p", {}, element("a", { href: new URL(`../${file}`, import.meta.url).href, download: file }, title), ", SHA-256 ", element("code", {}, sha256))),
  );
}

const listed = (names) => new Intl.ListFormat("en").format(names);
