// A draft of fewer steps, drawn by the page's own screens. Nothing is connected.
import init, { Lists, models, releases } from "../rules/rules.js";
import { drawAbout } from "./about.js";
import { drawReader } from "./drawn-reader.js";
import { element } from "./element.js";
import { drawPick } from "./pick.js";
import { fill } from "./releases.js";
import { nothing as none, withBrand } from "./steps.js";
import { SHAPES } from "./shapes.js";
const $ = (id) => document.getElementById(id), p = (...t) => element("p", {}, ...t), b = (t) => element("b", {}, t);
const button = (text, onclick, className = "alt", more = {}) => element("button", { type: "button", className, onclick, ...more }, text), actions = (...all) => element("div", { className: "actions" }, all);
let skip = false, timer, offers, who = "two";
const show = (drawn, isNew = true) => { clearInterval(timer); $("step").replaceChildren(...drawn.filter(Boolean)); $("cut").hidden = true; if (isNew) scrollTo(0, 0); };
await init({ module_or_path: await fetch(new URL("../rules/rules_bg.wasm", import.meta.url)) });
const all = models().map(({ brand, name, works, why_not: why, questions }) => ({ brand, name, works, why, questions: questions.map(({ model, text }) => ({ model, text })) }));
const MODEL = all.find((m) => m.works), known = releases();
// A model's shape, in mm from the top left of its front. `at` is where a key begins on its edge.
const X4PRO = SHAPES["Xteink X4 Pro"];
const PLAIN = X4PRO; // until a model is picked, the one that works
let shape = PLAIN, pretend = false, looked = null;
/** Draws the menu in a reader of this shape. `marks` are roles that are pointed at. */
// What a key does in the boot menu. Any other key does nothing there.
const DOES = { Left: ["Left", "move"], Right: ["Right", "move"], Up: ["Left", "move"], Down: ["Right", "move"], Power: ["Power", "select"], Reset: ["Reset", "restart"] };
/** The words on a key, as things are on the drawn reader now. */
const says = (role, { state, rows, marked }) => state === "started" ? `${role}: ${role === "Reset" ? "back to the menu" : `up to ${rows[marked].name}`}` : `${role}: ${DOES[role]?.[1] ?? "does nothing here"}`;
/** The key goes in for a moment, long enough to be seen. */
const sink = (key) => { key.classList.add("down"); clearTimeout(key.up); key.up = setTimeout(() => key.classList.remove("down"), 160); };
/** Makes a drawn key one to press. A click without a pointer comes from the keyboard. */
const live = (key, role, reader) => {
  const tag = element("span", {}), look = () => { tag.textContent = says(role, reader.menu); key.ariaLabel = tag.textContent; };
  key.append(tag); key.classList.add("live"); if (DOES[role]) key.classList.add("acts"); key.type = "button"; look(); key.onfocus = look;
  if (key.classList.contains("on")) { const rest = () => { tag.textContent = role; }; rest(); key.onpointerleave = key.onblur = rest; }
  key.onpointerenter = look;
  key.onpointerdown = () => sink(key);
  key.onclick = (e) => { if (!e.detail) sink(key); const act = DOES[role]?.[0]; if (act && (act === "Reset" || (reader.menu.state === "menu" && reader.menu.keys.includes(act)))) reader.press(act); look(); };
};
const picture = (rows, marks = [], keys = "work") => {
  const reader = drawReader($("reader"), rows), playing = keys === "work" && rows.length === 2; const box = $("reader").querySelector(".case"), [w, h] = shape.body, pc = (n, of) => `${(100 * n) / of}%`;
  box.classList.add("shaped"); box.style.aspectRatio = $("reader").style.aspectRatio = ""; box.style.aspectRatio = `${w} / ${h}`; $("reader").style.setProperty("--body", `${w} / ${h}`); $("reader").style.setProperty("--corner", shape.corner ? `${shape.corner / w * 100}% / ${shape.corner / h * 100}%` : "16px");
  const [x, y, sw, sh] = shape.screen; Object.assign($("reader").querySelector(".screen").style, { left: pc(x, w), top: pc(y, h), width: pc(sw, w), height: pc(sh, h) });
  box.querySelector(".home").remove();
  for (const { role, edge, at, long, touch, front } of shape.keys) {
    const on = marks.includes(role), key = element(playing ? "button" : "div", { className: `key ${edge ?? (touch ? "touch" : "front")}${on ? " on" : ""}` }, on && !playing ? element("span", {}, role) : "");
    Object.assign(key.style, front ? { left: pc(front[0], w), top: pc(front[1], h), width: pc(front[2], w), height: pc(front[3], h) } : touch ? { left: pc(touch[0], w), top: pc(touch[1], h), width: pc(touch[2], w) } : edge === "top" ? { left: pc(at, w), width: pc(long, w) } : { top: pc(at, h), height: pc(long, h) });
    if (playing) live(key, role, reader); else if (keys === "names") { key.classList.add("live"); key.append(element("span", {}, role)); }
    box.append(key);
  }
};
const USUAL = [{ name: "CrossPoint", version: "2.1.0" }, { name: "Licorice", version: "26102901" }];
picture(USUAL);
drawAbout($("foot"), { ...JSON.parse($("build").textContent) }, known.filter((f) => !f.nightly).map((f) => f.name), () => (kept.length ? drawKept(kept, () => "") : null));
const lists = new Lists(MODEL.brand, MODEL.name); let answered = await fill(lists);
offers = new Map(lists.offers().map((o) => { const { firmware, under, which, version, size, address } = o, page = lists.page(firmware); return [`${firmware} ${which}`, { firmware, under, which, version, size, address, page, from: new URL(page).host.replace(/^www\./, ""), listed: lists.has_list(firmware), stays: false }]; }));
const HAS = { two: [["CrossPoint", "2.1.0"], ["Licorice", "26102901"]], one: [["Stock firmware", "7.6.8, doesn't work beside the boot menu", true], null] };
let is, choice, open, names;
const all4 = [...new Set([...offers].map(([, o]) => o.under))].map((name) => ({ name, versions: [...offers].filter(([, o]) => o.under === name).map(([pick, o]) => ({ pick, ...o })) }));
const OWN = { name: "My firmware", versions: [{ pick: "own", which: "current" }], own: true };
const by = (pick) => [...all4, OWN].flatMap((f) => f.versions.map((v) => ({ ...v, name: f.name, own: f.own }))).find((v) => v.pick === pick);
const SAYS = { CrossPoint: "Open-source reading firmware", CrossInk: "A variant of CrossPoint", Licorice: "Made by Xteink" };
const WHICH = { current: "Current", previous: "Previous", nightly: "Nightly" };
function begin(which = who) {
  shape = PLAIN; looked = null; who = which; is = HAS[who]; choice = [null, null]; open = null; names = ["", ""]; skip = folded = false; more = null; filed = [false, false];
  picture(USUAL);
  for (const one of document.querySelectorAll("#who [data-who]")) one.ariaPressed = String(one.dataset.who === who);
  let picked = none();
  // `looked` is a model that doesn't work yet. It can be looked at, and with `pretend` also gone on with.
  const draw = (isNew) => {
    const later = looked && !pretend ? all.find((m) => m.brand === picked.brand && m.name === looked) : null, name = picked.model?.name ?? looked;
    shape = picked.model ? X4PRO : SHAPES[`${picked.brand} ${looked}`] ?? PLAIN;
    if (later) still([element("div", { className: "title" }, looked), element("div", { className: "lines short", ariaHidden: "true" }), element("div", { className: "last", ariaHidden: "true" }), element("p", { className: "tbc" }, "To be continued")], ""); else picture(USUAL);
    const drawn = drawPick(all, picked, (now) => { picked = now; looked = null; draw(false); }, () => (short ? list() : connect())), last = drawn.at(-1), [go, how] = last.children;
    if (cannot) last.replaceChildren(p("Open this on a computer, in Chrome, Edge or Firefox."), button("Copy the link", async ({ target }) => {
      try { await navigator.clipboard.writeText(location.href); target.textContent = "Copied"; } catch { target.after(p(element("code", { className: "address" }, location.href))); target.disabled = true; }
    }, "go"));
    else {
      if (!name) go.remove(); else { go.textContent = short ? `Connect my ${name}` : "Continue"; go.disabled = Boolean(later); }
      if (later) how.replaceChildren(b(`Not for the ${looked} yet. `), later.why.replace(/^Its keys and its screen.*/, "Its keys and screen are different, so the menu has to be made for it first.").replace(/^It has another chip.*/, "It is built on a different chip, and inkswitch has to be made for that one first.").replace(/^It needs at least.*/, "Nobody has made inkswitch work on it yet."));
      if (name && !later) drawn[1].append(" It takes a few minutes, and your books stay.");
      if (short && name && !later) drawn.splice(-1, 0, p("Plug it in, and press Power if it's asleep. Your browser then shows a list. Pick ", b(PORT), ": that is your reader."));
    }
    drawn.find((one) => one.className === "ask")?.replaceChildren(`Only the ${all.filter((m) => m.works).map((m) => `${m.brand} ${m.name}`).join(", ")} works so far. Have another? `, element("a", { href: "https://github.com/breferrari/inkswitch/issues" }, "Tell us on GitHub"), ".");
    show(drawn, isNew);
    for (const tile of $("step").querySelectorAll(".tiles button:disabled")) {
      const name = tile.firstChild.textContent, isBrand = tile.parentElement.getAttribute("aria-labelledby") === "brands", of = all.filter((m) => m.brand === name);
      tile.disabled = false; tile.classList.add("notyet"); tile.querySelector("small")?.remove(); tile.ariaLabel = `${name}, not yet`; tile.ariaPressed = String(isBrand ? picked.brand === name : looked === name);
      tile.onclick = () => { if (isBrand) { picked = withBrand(picked, name); looked = of.length === 1 ? of[0].name : null; } else { picked = { ...picked, model: null }; looked = name; } draw(false); };
    }
  };
  back = () => draw(true);
  draw(true);
}
let back, short = false, cannot = false, slow = false;
const PORT = "USB JTAG/serial debug unit";
/** The screen of the drawn reader with other content, and no keys. */
const still = (content, says, cable = false, marks = []) => { picture(USUAL, marks, marks.length ? "still" : "names"); $("reader").querySelector(".screen").replaceChildren(...content); $("reader").querySelector(".caption").textContent = says; if (cable) $("reader").querySelector(".case").append(element("div", { className: "cable" })); };
const page = () => [element("div", { className: "title" }, "Chapter 3"), element("div", { className: "lines", ariaHidden: "true" })];
const asleep = () => [];
function connect(failed) {
  still(asleep(), "", true, ["Power"]);
  show([
    element("h1", {}, "Connect your reader"),
    p(...(failed ?? ["Plug it in, and press Power if it's asleep. Your browser then shows a list. Pick ", b(PORT), ": that is your reader."])),
    actions(button("Connect", list, "go"), button("Back", () => back())),
    looked ? null : element("p", { className: "soft" }, "Box says X4C? inkswitch doesn't work on that one yet."),
  ]);
}
/** Stands for the browser's own window. */
function list() {
  const box = element("dialog", { className: "browser" }, element("p", {}, b("Your browser's list"), " (pretend)"),
    button(PORT, () => { box.remove(); look(); }), button("It is empty", () => { box.remove(); connect(["Not in the list? Press Power, or try another cable. Some cables only charge."]); }), button("Close it", () => { box.remove(); connect(["Not in the list? Press Power, or try another cable. Some cables only charge."]); }));
  document.body.append(box); box.showModal();
}
function look() {
  const bar = element("progress", { max: 1, value: 0, ariaLabel: "How far it is" }); still(page(), "", true);
  show([element("h1", {}, "Looking at your reader"), bar, element("p", { className: "soft" }, "Its screen won't change.")]);
  let at = 0, wait = slow ? 25 : 0; const say = $("step").querySelector(".soft"), usual = say.textContent;
  if (slow) say.textContent = "Your reader is slow to answer. Trying again.";
  timer = setInterval(() => { if (wait && --wait) return; say.textContent = usual; at += 4; bar.value = at / 100; if (at >= 100) board(); }, 90);
}
/** Two that would have the same name: the new one gets its version behind it. */
const called = (i) => { const v = by(choice[i]), j = 1 - i, other = choice[j] ? by(choice[j]) : null; return v.version && (other ? other.name === v.name : is[j]?.[0] === v.name) ? `${v.name} ${v.version}` : v.name; };
const after = () => is.map((x, i) => { const v = choice[i] && by(choice[i]); return v ? { name: names[i] || called(i), version: v.version ?? "" } : x && !x[2] && { name: names[i] || x[0], version: x[1] }; });
/** The menu as the reader will have it. A click on a name changes it there. */
function paint(set = true) {
  const rows = after(), is2 = rows.filter(Boolean); picture(is2, set ? [] : ["Power", "Reset"]); if (!set) return;
  const screen = $("reader").querySelector(".screen");
  $("reader").querySelector(".caption").textContent = "Click a name to change it";
  [...screen.querySelectorAll(".row")].forEach((row, n) => {
    const i = rows.indexOf(is2[n]), name = element("input", { className: "rename", value: is2[n].name, maxLength: 32, ariaLabel: `Name ${n + 1} in the menu`, oninput: (e) => { names[i] = e.target.value; }, onchange: () => board(false) });
    const one = row.cloneNode(true); one.firstChild.replaceWith(name); row.replaceWith(one);
  });
}
const act = () => { const now = choice.map((c, i) => c && [is[i]?.[0], by(c).own ? "my firmware" : by(c).name]).filter(Boolean); return !now.length ? (names.some((n, i) => n && n !== is[i]?.[0]) && !["name", "same"].includes(wrong) ? "Change the names" : null) : now.length > 1 && is[1] ? "Replace both" : now.length > 1 ? `Replace ${is[0][0]} and add ${by(choice[1]).own ? "my firmware" : by(choice[1]).name}` : now[0][0] ? `Replace ${now[0][0]} with ${now[0][1]}` : `Add ${now[0][1]}`; };
let more = null, folded = false, filed = [false, false];
/** Whether the firmware in this box can stay. The third entry says that it can't, or that it is damaged. */
const stays = (i) => Boolean(is[i]) && !is[i][2];
/** A firmware that stays is replaced only if another one can start meanwhile. */
const may = (i) => !stays(i) || stays(1 - i) || Boolean(choice[1 - i]);
/** Whether one that can't stay beside the menu still needs a new one, here or in the other box. */
const isShort = () => [0, 1].some((i) => is[i]?.[2] && is[i][0] !== DAMAGED && (!choice[i] || (!stays(1 - i) && !choice[1 - i])));
const DAMAGED = "Damaged firmware";
/** Whether the page has all it needs for this choice. */
const ready = (i) => !choice[i] || (Boolean(by(choice[i]).version) && wrong !== "fileother") || filed[i];
function board(isNew = true) {
  paint();
  const turn = (f) => { f(); board(false); };
  const small = (text, press) => element("a", { href: "#", className: "quiet", onclick: (e) => { e.preventDefault(); turn(press); } }, text);
  const opens = (i, text) => button(text, () => turn(() => { open = open === i ? null : i; more = null; }), "alt", { ariaExpanded: String(open === i), ariaPressed: String(open === i), style: "padding:7px 12px" });
  const drop = (i) => { choice[i] = null; names[i] = ""; filed[i] = false; };
  const undo = (i) => () => { drop(i); if (choice[1 - i] && !may(1 - i)) drop(1 - i); open = more = null; };
  const box = (i) => {
    const mine = choice[i] && by(choice[i]), was = is[i], row = (...all) => element("div", { className: "actions close", style: "margin:8px 0 4px;align-items:center" }, all);
    if (!mine) return element("li", { className: open === null ? "slot" : open === i ? "slot work" : "slot dim" }, element("strong", {}, was ? was[0] : "Empty"), element("small", {}, was ? was[1] : wrong === "empty" ? "Was a set-up cut off? Then restore your backup first." : wrong === "none" ? "Room for a firmware" : "Room for a second firmware"), mayNotKeep(i), may(i) ? row(opens(i, was ? "Replace" : "Add a firmware")) : "");
    const versions = mine.own ? [] : all4.find((f) => f.name === mine.name).versions;
    return element("li", { className: open === null ? "slot" : open === i ? "slot work" : "slot dim" }, element("strong", {}, mine.name),
      element("small", {}, mine.version ?? (filed[i] ? "Your file" : "Needs its file"), versions.length > 1 && more !== i ? [" ", small("Another version", () => { more = i; open = null; })] : ""),
      more === i ? element("div", { className: "actions close versions", style: "margin:4px 0" }, versions.map((v) => button([WHICH[v.which], element("small", {}, v.version ?? "")], () => turn(() => { choice[i] = v.pick; more = null; }), "alt", { ariaPressed: String(v.pick === choice[i]), style: "padding:5px 9px" }))) : "",
      mine.which === "nightly" ? element("small", { className: "untried" }, "Not tried with inkswitch yet.") : "",
      wrong === "nosum" && choice[i] === "own" && filed[i] ? element("small", { className: "untried" }, "Can't check if this is the original.") : "",
      mayNotKeep(i),
      was ? element("small", {}, `replaces ${was[0]}`) : "",
      row(opens(i, "Change it"), small(was ? `Keep ${was[0]}` : "Leave it empty", undo(i))));
  };
  const card = (f) => element("button", { type: "button", className: "fw", ariaPressed: String(f.versions.some((v) => v.pick === choice[open])), onclick: () => turn(() => { choice[open] = f.versions.find((v) => v.which === "current")?.pick ?? f.versions[0].pick; names[open] = ""; filed[open] = false; open = null; }) }, element("b", {}, f.own ? "A file of your own" : f.name), element("small", {}, f.own ? "Any firmware for the X4 Pro" : SAYS[f.name] ?? ""));
  const grid = open === null ? [] : [element("div", { className: open ? "joined second" : "joined" }, element("h2", {}, is[open] ? `Replace ${is[open][0]} with` : "Add"), element("div", { className: "fws", role: "group", ariaLabel: "The firmwares" }, [...(wrong === "list" ? [] : all4), OWN].map(card)))];
  const files = [0, 1].filter((i) => !ready(i)).map((i) => { const mine = by(choice[i]);
    return element("div", { className: "file drop" }, ...(mine.own ? ["Drop your file here, or "] : [element("a", { href: "#", onclick: (e) => e.preventDefault() }, `Download ${mine.name} from ${mine.from}`), ". Then drop it here, or "]), button("Choose the file", () => turn(() => { filed[i] = true; }), "alt", { style: "padding:6px 12px" })); });
  const gone = is.filter((x, i) => x && choice[i]).map((x) => x[0]), title = act(), can = title && open === null && ready(0) && ready(1) && !isShort();
  const tick = element("input", { type: "checkbox", id: "skip", checked: skip, onchange: () => turn(() => { skip = tick.checked; }) });
  show([
    element("h1", {}, title ? "This is what your reader gets" : "This is on your reader"),
    title && !isShort() ? null : p(wrong === "none" ? "Nothing on it can start. Give it a firmware." : is[1] ? "Replace one, or both." : is[0][2] ? "Pick two firmwares. The stock one doesn't work beside the boot menu." : "Add a second firmware."),
    element("ul", { className: "pair" }, box(0), box(1)),
    ...(wrong === "list" && open !== null ? [element("div", { className: "note", role: "status" }, "Couldn't get the list of versions. A file of your own still works. ", quiet("Try again", () => { wrong = ""; board(false); }))] : []), ...grid, ...files, refusal(),
    can && element("ul", { className: "reasons" }, ["Your books stay.", gone.length && `${gone.join(" and ")} ${gone.length > 1 ? "are" : "is"} removed.${skip ? "" : gone.length > 1 ? " They stay in your backup." : " It stays in your backup."}`, "Keep the cable in until it's done. If it comes out, your reader may not start until you fix it here."].filter(Boolean).map((t) => element("li", {}, t))),
    can && element("p", { className: "skip" }, element("label", { htmlFor: "skip" }, tick, " Skip the backup")),
    actions(...[can && button(title + (skip ? ", without a backup" : ""), () => work(skip ? 40 : 0), "go"), element("span", { className: "together" }, button("Cancel", () => begin()), element("a", { href: "#", className: "quiet", onclick: (e) => { e.preventDefault(); restore(); } }, "Restore a backup"))].filter(Boolean)),
    can && element("details", { open: folded, ontoggle: (e) => { folded = e.target.open; } }, element("summary", {}, "Everything that changes"), whole()),
  ], isNew);
}
/** Of a firmware that may not keep to the read-only mark: in its box, and in the whole list. */
const itsOwn = () => { const two = after()[1]; return `Don't use the update of ${two?.name ?? two?.[0]} itself. It may replace the other one.`; };
const mayNotKeep = (i) => (wrong === "own" && i === 1 && act() && ready(0) && ready(1) ? element("small", {}, itsOwn()) : "");
/** Everything that is on the reader and everything that is written, closed until somebody asks. The real page has it from the rules. */
function whole() {
  const rows = after(), list = (title, items) => [element("h3", {}, title), element("ul", {}, items.map((t) => element("li", {}, t)))];
  const place = (i) => ["First slot", "Second slot"][i], full = (x) => (x ? `${x.name ?? x[0]} ${x.version ?? x[1]}` : "empty");
  return element("div", { className: "all" },
    ...list("On your reader now", [...is.map((x, i) => `${place(i)}: ${full(x)}`), "Your settings, with your Wi-Fi networks and passwords", "Other things your firmware keeps on the reader", "A crash report, if there is one"]),
    ...list("What is written", ["The boot menu", ...rows.flatMap((x, i) => (choice[i] ? [`${place(i)}: ${full(x)}`] : [])), "The names in the menu", "Both slots are marked as read-only, so that no firmware puts its own update over the other one. To update one, come back to this page.", ...(wrong === "own" ? [itsOwn()] : [])]),
    ...list("What stays", ["Your books and everything else on the card", "Your settings, with your Wi-Fi networks and passwords", ...rows.flatMap((x, i) => (choice[i] || !x ? [] : [`${place(i)}: ${full(x)}`]))]));
}
// What the page says when something is wrong.
let wrong = "";
const quiet = (text, act) => element("a", { href: "#", className: "quiet", onclick: (e) => { e.preventDefault(); act(); } }, text);
const withRestore = (first) => actions(first, quiet("Restore a backup", () => restore()));
const stopped = (title, ...rest) => { still(page(), "", true); show([element("h1", {}, title), ...rest]); };
const start = () => button("Back", () => begin(), "go");
const SCREENS = {
  unread: () => stopped("The page can't read your reader", p(b("Nothing was written to it.")), p("Try another cable: some only charge. And close any other tab or program that uses the reader."), actions(button("Try again", () => connect(), "go"), button("Back", () => begin()))),
  other: () => stopped("This doesn't look like an X4 Pro", p("Its chip or its layout is another one, so inkswitch can't go on it."), withRestore(start())),
  made: () => stopped("This doesn't look like an X4 Pro", p("The firmware on it was made for another model. Check the name on the box."), withRestore(start())),
  locked: () => stopped("This reader is locked", p("Its maker or seller closed it, so inkswitch can't go on it."), actions(start())),
  newer: () => stopped("Your reader has a newer inkswitch", p("This page is older and doesn't know it. Load the page again."), actions(button("Load it again", () => begin(), "go"))),
  cut: () => cut(60),
  cutelse: () => stopped("The set-up was cut off", p(b("Your reader may not start now, and that can be fixed.")), p("Restore the backup from before it."), actions(button("Restore a backup", () => restore(), "go"), button("Back", () => begin()))),
  repair: () => stopped("Your reader needs a repair", p(b("Your reader may not start now, and that can be fixed.")), p("Restore a backup of it."), actions(button("Restore a backup", () => restore(), "go"), button("Back", () => begin()))),
  trial: () => stopped("An update isn't finished", p("Unplug your reader and let it start once. Then connect it again."), actions(start())),
  noroom: () => stopped("The backup wasn't saved", p(b("Nothing was written to your reader.")), p("Your browser has no room for it. Free some space on your computer, then try again."), actions(button("Try again", () => work(), "go"), button("Back", () => begin()))),
  private: () => stopped("The backup wasn't saved", p(b("Nothing was written to your reader.")), p("Your browser doesn't let the page keep files. A private window can be the reason. Open the page in a normal one."), actions(button("Try again", () => work(), "go"), button("Back", () => begin()))),
  changed: () => stopped("Your reader has changed", p(b("Nothing was written to it.")), p("It is not as the page saw it before."), actions(button("Look again", () => look(), "go"))),
};
const FILES = { filebad: "That file is damaged.", filemodel: "That file was made for another model.", filebig: "That file is too big for this reader.", fileold: "That version doesn't work with inkswitch.", fileno: "That file is not a firmware.", fileother: "That file is not CrossInk 2.1.0." };
const refusal = () => FILES[wrong] && element("p", { className: "note", role: "status" }, FILES[wrong], wrong === "fileother" ? [" ", quiet("Use it anyway", () => { choice[1] = "own"; filed[1] = true; wrong = ""; board(false); })] : "");
function showWrong(which) {
  begin("two"); wrong = which;
  if (SCREENS[which]) return SCREENS[which]();
  if (which === "damaged") is = [is[0], [DAMAGED, "It may not start", true]];
  if (which === "stay") is = [is[0], ["Stock firmware", "7.6.8, doesn't work beside the boot menu", true]];
  if (which === "empty" || which === "single") is = [is[0], null];
  if (which === "none") is = [[DAMAGED, "It may not start", true], null];
  if (which === "list") open = 1;
  if (which === "nosum") { choice = [null, "own"]; filed = [false, true]; }
  if (which === "name") names = ["Leitür \u263A", ""];
  if (which === "only") names = ["Daily", ""];
  if (which === "same") names = ["Reader", "Reader"];
  if (FILES[which]) choice = [null, which === "fileother" ? [...offers.keys()].find((k) => k.startsWith("CrossInk") && k.endsWith("current")) : "own"];
  board();
  if (which === "name") $("reader").querySelector(".caption").textContent = "The menu can't show \u263A";
  if (which === "same") $("reader").querySelector(".caption").textContent = "Give them two different names";
}
$("wrong").onchange = (e) => (e.target.value ? showWrong(e.target.value) : begin());

/** The backups that this browser kept, made up. */
let kept = [["31 December 2026, 11:36", "CrossPoint 2.1.0 and Licorice 26102901"], ["28 December 2026, 19:02", "Stock firmware 7.6.8, as sold"], ["24 December 2026, 15:20", "CrossInk 2.1.0", true]];
/** A deletion can be taken back while the row is on the screen. */
function drawKept(all, first) {
  return element("ul", { className: "kept" }, all.map((one) => {
    const row = element("li"), at = kept.indexOf(one);
    const there = () => row.replaceChildren(element("span", {}, one[0], element("small", {}, one[1])), first(one), quiet("Delete", () => {
      kept = kept.filter((other) => other !== one);
      row.replaceChildren(element("span", {}, "Deleted. ", quiet("Undo", () => { kept.splice(at, 0, one); there(); })));
    }));
    there();
    return row;
  }));
}
/** One of another reader can't go to this one, but it holds passwords, so it can be deleted. */
const group = (title, all) => (all.length ? [element("h2", {}, title), drawKept(all, (one) => (one[2] ? "" : button("Restore", () => {})))] : []);
function restore() {
  still(page(), "", true);
  show([element("h1", {}, "Restore a backup"), p("Pick a backup of this X4 Pro. All of your reader is replaced with it."),
    ...(kept.length ? [...group("Kept in this browser", kept.filter((one) => !one[2])), ...group("From another reader", kept.filter((one) => one[2])),
      element("p", { className: "soft" }, "They hold your Wi-Fi passwords."), element("h2", {}, "Or a file")] : []),
    element("div", { className: "file drop" }, "Drop it here, or ", button("Choose the file", () => {}, "alt", { style: "padding:6px 12px" })), actions(button("Back", () => board()))]);
}
/** The box in front of a step. The check mark is cut out of the ink: a pen of 2 by 3 pixels goes through these places. */
const CHECK = [[2, 6], [3, 7], [4, 8], [5, 7], [6, 6], [7, 5], [8, 4], [9, 3], [10, 2]];
function tickBox() {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"), path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  for (const [name, value] of [["viewBox", "0 0 14 14"], ["width", 14], ["height", 14], ["shape-rendering", "crispEdges"], ["aria-hidden", "true"]]) svg.setAttribute(name, value);
  path.setAttribute("d", CHECK.map(([x, y]) => `M${x} ${y}h2v3h-2z`).join("")); path.setAttribute("fill", "currentColor");
  svg.append(path); return svg;
}
/** A finished step refreshes as an e-ink screen does: the opposite for a moment, then the ink. */
function finish(line) {
  if (matchMedia("(prefers-reduced-motion:reduce)").matches) return void (line.className = "done");
  line.className = "turning"; setTimeout(() => { line.className = "done"; }, 110);
}
function work(from = 0) {
  still(page(), "", true);
  const got = choice.filter(Boolean).map(by).filter((c) => !c.own), each = 10 / got.length;
  // The title of a step while it runs, its line in the list, and where on the bar it ends.
  const steps = [skip ? null : ["Saving a backup", "Save a backup", 40], ...got.map((c, i) => [`Getting ${c.name}`, `Get ${c.name}`, 40 + each * (i + 1)]), ["Writing to your reader", "Write to your reader", 90], ["Checking", "Check it", 100]].filter(Boolean);
  const bar = element("progress", { max: 1, value: from / 100, ariaLabel: "How far it is" }), head = element("h1", {}), lines = steps.map(([, line]) => element("li", {}, tickBox(), line));
  show([head, bar, element("ol", { className: "going" }, ...lines), p("Your reader's screen won't change until it's done."), p("Keep the cable in and this page open.")]); $("cut").hidden = false;
  let at = from; const say = () => {
    const now = Math.max(0, steps.findIndex(([, , end]) => at < end)); head.textContent = steps[now][0]; bar.value = at / 100;
    const start = now ? steps[now - 1][2] : 0, part = (at - start) / (steps[now][2] - start);
    lines.forEach((line, i) => { if (i < now && line.className === "now") finish(line); else if (i < now && line.className !== "turning") line.className = "done"; else if (i >= now) line.className = i === now ? "now" : ""; if (i === now) line.dataset.ink = part < 1 / 3 ? 1 : part < 2 / 3 ? 2 : 3; line.ariaCurrent = i === now ? "step" : null; });
  }; say();
  timer = setInterval(() => { at += 0.8; if (at >= 100) done(); else say(); }, 90);
  $("cut").onclick = () => cut(at);
}
const cut = (at) => show(at < 50
  ? [element("h1", {}, "The connection ended"), p(b("Nothing was written to your reader.")), p("Plug the cable in again."), actions(button("Try again", () => work(skip ? 40 : 0), "go"))]
  : [element("h1", {}, "The set-up was cut off"), p(b("Your reader may not start now, and that can be fixed.")), p(skip ? "Continue on this computer. There is no backup to go back to." : "Check the cable and continue, on this computer."), actions(button("Continue", () => work(at), "go"), skip ? null : button("Put it back as it was", () => begin()))]);
const done = () => { paint(false); $("reader").querySelector(".caption").textContent = "Try it. Waking from sleep opens your book, not the menu."; show([
  element("h1", {}, "Your reader is set up"),
  p("Unplug it and press Power. The menu opens."),
  skip ? null : p("Your backup is ", element("a", { href: "#", onclick: (e) => e.preventDefault() }, "x4-pro-2026-12-31.zip"), " in your downloads. It holds your Wi-Fi passwords, so don't share it. This browser keeps a copy too, until you delete it."),
  element("p", { className: "soft" }, "Nothing happens? Press Reset, then Power."),
  element("p", { className: "soft" }, skip ? "To change this, come back to this page." : "To change or undo this, come back to this page."),
]); };
for (const [id, turn] of [["pretend", () => (pretend = !pretend)], ["short", () => (short = !short)], ["cannot", () => (cannot = !cannot)]]) $(id).onclick = (e) => { e.target.ariaPressed = String(turn()); begin(); };
// The mark leads to the first screen. While the reader is copied or written it does nothing: leaving would cut that off.
$("slow").onclick = (e) => { slow = !slow; e.target.ariaPressed = String(slow); begin(); };
$("home").onclick = (e) => { e.preventDefault(); if ($("cut").hidden) { document.querySelector("dialog")?.remove(); begin(); } };
for (const one of document.querySelectorAll("#who [data-who]")) one.onclick = () => begin(one.dataset.who);
begin();
