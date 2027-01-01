// Draws the front of a reader from its shape: the body, the screen, and each key at its place. It names no model and knows no menu.
import { element } from "./element.js";

/** For a model whose shape is not known: an outline without keys, and none that is wrong. */
const PLAIN = { body: [69, 111], screen: [6.5, 6.5, 56, 90], keys: [] };

const share = (part, whole) => `${(100 * part) / whole}%`;

/** Draws a reader of this shape into `place`. `make(role)` gives the element of a key. The lengths are in mm, so all is drawn as a share of the body. */
export function drawShape(place, shape, screen, make) {
  const { body, corner, screen: at, keys } = shape ?? PLAIN, [wide, high] = body;
  const lay = (one, [x, y, w, h]) => Object.assign(one.style, { left: share(x, wide), top: share(y, high), width: share(w, wide), ...(h && { height: share(h, high) }) });
  // The shadow behind the body has the same form.
  place.style.setProperty("--body", `${wide} / ${high}`);
  place.style.setProperty("--corner", corner ? `${share(corner, wide)} / ${share(corner, high)}` : "16px");
  lay(screen, at);
  return element("div", { className: "case" }, screen, keys.map(({ role, on, place: [from, long, ...more] }) => {
    const key = make(role);
    key.classList.add("key", on);
    if (on === "top") Object.assign(key.style, { left: share(from, wide), width: share(long, wide) });
    else if (on === "left" || on === "right") Object.assign(key.style, { top: share(from, high), height: share(long, high) });
    else lay(key, [from, long, ...more]);
    return key;
  }));
}
