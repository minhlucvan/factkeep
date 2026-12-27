// The pages of a space: the list at the side, search, reading and history. It uses the functions of `app.js` and
// `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

/** All scripts of the app share their names, so this one keeps its own to itself. */
const spacePages = (() => {

/** Addresses are written here as if there were one space. `h` and `ask` put the space before them, and `inside` does it
    for the address bar. */
const PAGES = "/pages/";
const pageAddress = (name, version) => name ? `${PAGES}${name}${version ? `?v=${version}` : ""}` : PAGES.slice(0, -1);
const inPages = (path) => path === pageAddress() || path.startsWith(PAGES);
const api = (path, query) => ask(`/api/${path}${query ? `?${new URLSearchParams(query)}` : ""}`);

const lastPart = (name) => name.slice(name.lastIndexOf("/") + 1);
const parents = (name) => name.split("/").slice(0, -1).map((_, at, parts) => parts.slice(0, at + 1).join("/"));
const byWhom = (by) => called.who(by?.person ?? by?.agent);

/** The places that a person opened in the list, the way to the page they read, and what stands in each. The way closes
    again behind them. The first place of all has no name. */
const tree = { open: new Set([""]), way: new Set(), known: new Map(), most: new Map(), turn: 0, seen: null };
const isOpen = (name) => tree.open.has(name) || tree.way.has(name);
/** So many are shown of an open place at first, so that one does not push all others away, and so many more at a press.
    The first place is the list itself. */
const [FIRST, FURTHER, PART_OF_LIST] = [8, 40, 200];
const mostOf = (place) => tree.most.get(place) ?? (place ? FIRST : PART_OF_LIST);

function pagesPlace(path, query) {
  const name = path.slice(PAGES.length);
  const withTree = async (asked) => (await Promise.all([asked, loadTree()]))[0];
  if (!name && query.has("find")) return { ask: () => withTree(askFound(query.get("find"))), draw: drawFound, fresh: freshList };
  if (!name) return { ask: () => withTree(askSpace()), draw: drawPlace, fresh: async (found) => { if (state.view?.steps || arePages(found)) await again(); } };
  return { ask: () => askPage(name, query), draw: (view) => view.elsewhere ? goElsewhere(name) : view.doc ? drawPage(view) : drawFolder(view), fresh: (found) => freshPage(name, found) };
}

// ---- The list at the side ----

/** What stands in one place, in so many parts. A folder can have thousands of pages, and nobody reads such a list. */
async function placesIn(name, parts = Infinity) {
  const places = [];
  for (let at = 1; ; at++) {
    const { places: part, total } = await api("pages", { in: name, after: places.at(-1)?.key ?? "" });
    places.push(...part);
    if (!part.length || places.length >= total || at >= parts) return { places, total };
  }
}

async function loadTree() {
  const turn = ++tree.turn;
  const names = [...new Set([...tree.open, ...tree.way])];
  const found = await Promise.all(names.map((name) => placesIn(name, Math.ceil(mostOf(name) / PART_OF_LIST))));
  if (turn !== tree.turn) return;
  names.forEach((name, at) => tree.known.set(name, found[at]));
  drawSide();
}

/** What a person comes for each day, and what stands behind it. Each has its address, its name, and what else belongs to
    it. */
const PLACES = [["/today", "Today"], ["/journal", "Journal"], ["/people", "People", "/agents/"], ["/start", "Start"]];
const DRAWN = { "/today": "day", "/journal": "journal", "/people": "people", "/start": "start" };
const WORK = [["/", "Board", "/t/", "/new"], ["/artifacts", "Artifacts", "/w/"], ["/agents", "Agents"], ["/tips", "Tips"], ["/plugins", "Plugins"], ["/activity", "Activity"]];

/** Marks the place that is open. The links stay the same ones, so the keyboard does too. With a second space each
    address begins to name its own, also here. */
function markPlace(path) {
  const [, name] = /^\/w\/(.+)/.exec(path) ?? [];
  // These are read as pages, and stand where a person met them. The rule of a folder stands nowhere at the side.
  const here = !name || /[?&](stored|since|side)=/.test(location.search) ? path : name.startsWith("agents/") ? "/people" : name.startsWith("sys/folders/") ? null : name.startsWith("sys/drafts/") ? "/today" : path;
  for (const it of $("side").querySelectorAll("[data-at]")) {
    const [own, ...starts] = it.dataset.at.split(" ");
    it.setAttribute("href", inside(own));
    const is = here === own || starts.some((start) => here?.startsWith(start));
    if (is) it.setAttribute("aria-current", "page");
    else it.removeAttribute("aria-current");
  }
  // What stands behind the work stays closed. Its name says where the reader is.
  const at = $("side").querySelector(".behind-it [aria-current]");
  $("side").querySelector(".behind-it .at").textContent = at ? ` · ${at.textContent}` : "";
}

/** The side stands beside every page. Only a page of the space takes the whole width. */
function showSide(here) {
  document.body.classList.toggle("paged", inPages(here));
  if (!inPages(here)) tree.way.clear();
  if (!$("side")) {
    document.body.classList.add("sided");
    const names = (all) => h("ul", { class: "places" }, all.map(([href, name, ...more]) => h("li", {}, h("a", { href, onclick: goTo, "data-at": [href, ...more].join(" ") }, DRAWN[href] && icon(DRAWN[href]), name))));
    const find = h("input", { type: "search", "data-name": "find", placeholder: "Find a page", "aria-label": "Find a page", oninput: soon });
    const list = h("div", { id: "tree" });
    const side = h("nav", { id: "side", "aria-label": "This space", onkeydown: (event) => { if (event.key === "Escape") toggleSide(false); } }, h("div", { class: "stays" }, people.chooser(), names(PLACES)),
      h("details", { class: "behind-it" }, h("summary", {}, icon("work"), "Work", h("span", { class: "at" })), names(WORK)),
      h("a", { href: pageAddress(), class: "all-of-them", onclick: goTo, "data-at": `${pageAddress()} ${PAGES}` }, icon("pages"), "Pages"), find, list,
      h("a", { href: "/trash", class: "all-of-them", onclick: goTo, "data-at": "/trash" }, icon("trash"), "Trash"));
    $("main").before(h("button", { type: "button", id: "all-pages", class: "plain", "aria-controls": "side", "aria-expanded": "false", onclick: () => toggleSide() }, "Menu"), side);
    // A page of the space reads the list by itself.
    if (!inPages(here)) loadTree().catch((error) => error.status === 401 ? null : news(sentence(error.message)));
  }
  markPlace(here);
  const box = field_("find");
  // What a person types is never taken away under them.
  if (document.activeElement !== box) box.value = new URLSearchParams(location.search).get("find") ?? "";
  drawSide();
}

const field_ = (name) => document.querySelector(`[data-name="${name}"]`);

/** On a narrow screen the list stands above the page, and only when someone wants it. */
function toggleSide(open = !document.body.classList.contains("side-open")) {
  document.body.classList.toggle("side-open", open);
  $("all-pages").setAttribute("aria-expanded", String(open));
  if (!open) $("all-pages").focus();
}

function drawSide() {
  const list = $("tree");
  if (!list || !tree.known.has("")) return;
  const pressed = list.contains(document.activeElement) ? document.activeElement.dataset.name : null;
  list.replaceChildren(drawPlaces(""));
  if (!tree.known.get("").places.length) list.replaceChildren(h("p", { class: "soft small" }, "There are no pages yet."));
  if (pressed) [...list.querySelectorAll("[data-name]")].find((it) => it.dataset.name === pressed)?.focus({ preventScroll: true });
  keepInSight(list.querySelector("[aria-current]"));
}

/** Moves only the side, and only when the reader came to another page. Whoever moved it themselves looks for something. */
function keepInSight(row) {
  if (!row || tree.seen === row.dataset.name) return;
  tree.seen = row.dataset.name;
  const [side, at] = [$("side").getBoundingClientRect(), row.getBoundingClientRect()];
  // What stays at the top covers what is below it.
  const top = Math.max(side.top, getComputedStyle($("side").querySelector(".stays")).position === "sticky" ? $("side").querySelector(".stays").getBoundingClientRect().bottom : side.top);
  if (at.bottom > side.bottom || at.top < top) $("side").scrollTop += at.top - (top + side.bottom) / 2;
}

/** The names of what stands in one place. Where two would look the same, each says its own for programs too. */
function namesIn(places) {
  const names = new Map(places.map(({ key: name, page, written }) => [name, page?.title ?? called.place(name, written)]));
  const isAlike = called.alike([...names.values()]);
  return ({ key: name }) => [h("bdi", {}, names.get(name)), isAlike(names.get(name)) && h("span", { class: "soft small machine" }, " ", lastPart(name))];
}

function drawPlaces(place) {
  const here = inPages(pathHere()) ? pathHere().slice(PAGES.length) : null;
  const { places: all, total } = tree.known.get(place) ?? { places: [], total: 0 };
  const most = mostOf(place);
  const isHere = ({ key: name }) => name === here || here?.startsWith(`${name}/`);
  // A few more take less room than the words that say so.
  const places = all.length <= most + 2 ? [...all] : all.filter((one, at) => at < most || isHere(one));
  // Of a very long place only the first part is known, and the page that is open can be further down.
  const rest = place ? here?.startsWith(`${place}/`) && here.slice(place.length + 1) : here;
  if (rest && all.length < total && !all.some(isHere)) {
    const name = (place ? `${place}/` : "") + rest.split("/")[0];
    places.push({ key: name, page: name === here && state.view?.key === here && state.view.title ? { title: state.view.title, opens: true } : null, below: name === here ? 0 : 1 });
  }
  const nameOf_ = namesIn(all.concat(places.filter((one) => !all.includes(one))));
  const more = () => {
    tree.most.set(place, most + (place ? FURTHER : PART_OF_LIST));
    drawSide();
    // The keyboard goes on with the first one that is new.
    const next = all.find((one, at) => at >= most && !isHere(one));
    [...$("tree").querySelectorAll("a")].find((it) => it.dataset.name === `go ${next?.key}`)?.focus({ preventScroll: true });
    if (mostOf(place) > all.length && all.length < total) loadTree().catch((error) => news(sentence(error.message)));
  };
  return h("ul", {}, places.map(({ key: name, page, below, written }) => {
    const title = page?.title ?? called.place(name, written);
    const open = isOpen(name);
    const turn = () => {
      if (open) [tree.open, tree.way].forEach((all) => all.delete(name));
      else tree.open.add(name);
      drawSide();
      if (!open) loadTree().catch((error) => news(sentence(error.message)));
    };
    return h("li", {},
      h("div", { class: "place-row" },
        below ? h("button", { type: "button", class: "turn", "data-name": `turn ${name}`, "aria-expanded": String(open), "aria-label": `Pages below ${plain(title)}`, onclick: turn }) : h("span", { class: "turn" }),
        h("a", { href: placeAddress(name, page), "data-name": `go ${name}`, onclick: goTo, title: name, "aria-current": name === here ? "page" : null }, page ? signOf(name, page) : icon("folder"), nameOf_({ key: name }))),
      open && below ? drawPlaces(name) : null);
  }), places.length < total && h("li", {}, h("button", { type: "button", class: "plain small", "data-name": `more ${place}`, onclick: more }, `${(total - places.length).toLocaleString("en")} more`)));
}

/** What the editor cannot open, such as a table or an image, is still shown by the page that knows it. */
const placeAddress = (name, page) => page && !page.opens ? address(name) : pageAddress(name);

function goTo(event) {
  document.body.classList.remove("side-open");
  $("all-pages")?.setAttribute("aria-expanded", "false");
  follow(event);
}

/** Tasks and decisions are written all the time, and none of them is a page. */
const arePages = (found) => !found.length || found.some(({ key: name }) => !name.startsWith("sys/"));

async function freshList(found) {
  if (arePages(found)) await loadTree();
}

// ---- Search ----

let typed = null;
function soon(event) {
  const words = event.currentTarget.value;
  clearTimeout(typed);
  typed = setTimeout(() => {
    const to = words.trim() ? `${pageAddress()}?${new URLSearchParams({ find: words })}` : pageAddress();
    // One search is one step back, however many letters it had.
    const more = pathHere() === pageAddress() && new URLSearchParams(location.search).has("find");
    history[more ? "replaceState" : "pushState"](null, "", inside(to));
    open(false);
  }, 150);
}

const askFound = async (words) => ({ words, ...await api("pages/find", { words }) });

function drawFound({ words, found, total }) {
  header();
  document.title = `${plain(words)} · Factkeep`;
  const rows = found.map(({ key: name, title, line, opens }) => h("li", {},
    h("a", { href: placeAddress(name, { opens }), onclick: goTo }, h("bdi", {}, title)),
    h("p", { class: "soft small" }, key(name)),
    line && h("p", { class: "line" }, line)));
  $("main").replaceChildren(h("article", { class: "page" }, h("h1", {}, "Found"),
    h("p", { class: "soft", role: "status" }, total ? (total > found.length ? `The best ${found.length} of ${total} pages` : many(total, "page")) : words.trim() ? "No page has these words. Try fewer, or another one." : "Type a word."),
    h("ul", { class: "found" }, rows)));
}

// ---- One place ----

const askBelow = async (name) => ({ key: name, places: (await placesIn(name)).places });

function belowList(places) {
  const nameOf_ = namesIn(places);
  return h("ul", { class: "below" }, places.map(({ key: name, page, below }) => h("li", {},
    h("a", { href: placeAddress(name, page), onclick: goTo, title: name }, nameOf_({ key: name })),
    h("span", { class: "soft small" }, below ? many(below, "page") + " below" : ""))));
}

async function askSpace() {
  const [below, steps] = await Promise.all([askBelow(""), firstSteps.askSteps()]);
  return { ...below, steps };
}

function drawPlace(view) {
  const { places, steps } = view;
  state.view = view;
  header();
  document.title = "Pages · Factkeep";
  $("main").replaceChildren(h("article", { class: "page" }, h("h1", {}, "Pages"), firstSteps.card(steps),
    places.length ? belowList(places) : h("p", { class: "soft" }, "There are no pages yet.")));
}

/** A place without a page of its own. */
function drawFolder({ key: name, below }) {
  header();
  const title = calledAt(name);
  document.title = `${plain(title)} · Factkeep`;
  $("main").replaceChildren(h("div", { class: "page-bar" }, crumbs(name), more(nameForPrograms(name))), h("article", { class: "page folder" }, face(icon("folder")), h("h1", {}, h("bdi", {}, title)),
    below.all ? collection.box() : h("p", { class: "soft" }, "There is no page here. Look for it in the list.")));
}

/** What a place is called. One that has a page is called as that page. */
function calledAt(place) {
  const row = tree.known.get(place.includes("/") ? place.slice(0, place.lastIndexOf("/")) : "")?.places.find((one) => one.key === place);
  return row?.page?.title ?? called.place(place, row?.written);
}

/** The way down to a page. */
function crumbs(name) {
  return h("nav", { class: "crumbs", "aria-label": "Where this page lies" }, parents(name).map((place) => h("a", { href: pageAddress(place), title: place, onclick: goTo }, h("bdi", {}, calledAt(place)))));
}

// ---- One page ----

async function askPage(name, query) {
  tree.way = new Set([...parents(name), name]);
  const version = query.get("v");
  const [view, below] = await Promise.all([
    api("page", { key: name, ...(version ? { version } : {}) }).catch((error) => {
      if (error.more?.code === "no_text") return { elsewhere: true };
      if (error.status !== 404) throw error;
    }),
    collection.askBelow(name, query),
    loadTree(),
  ]);
  // What anyone asked stands under the newest version, and a page in the trash is not worked on.
  const isNewest = view?.doc && view.version === view.newest;
  const [under, review] = await Promise.all([isNewest && !view.trashed ? underPage.askFor(name) : null, isNewest ? yesPart.askFor({ key: name, ...view }) : null]);
  return { key: name, ...view, below, under, review };
}

/** A picture or a file has its own place, where it can be looked at. */
function goElsewhere(name) {
  window.history.replaceState(null, "", inside(address(name) + location.search));
  open(true);
}

const more = (...children) => h("details", { class: "more-of" }, h("summary", {}, "More"), h("div", { class: "card" }, children));
const nameForPrograms = (name) => h("p", { class: "small" }, "Its name for programs is ", key(name), ".");

/** What a person seldom does with a page. It says what a press does before the press. */
function moreOf(view) {
  const { from_file: file } = view;
  if (!view.writes || view.version !== view.newest || view.trashed) return more(nameForPrograms(view.key));
  return more(nameForPrograms(view.key),
    h("p", { class: "small" }, "In the trash, the page is out of every list. All its versions stay, and its address brings it back."),
    file && h("p", { class: "small" }, "It is also a file: ", h("strong", {}, h("bdi", {}, file.path)), " in the folder ", key(file.folder), ". That file moves to the trash on that computer when the folder is next compared."),
    button("Move to the trash", async (event) => {
      if (await send(event, "/api/page/trash", { key: view.key, saw: view.version })) await open(false, () => $("main"));
    }));
}

function drawPage(view) {
  header();
  document.title = `${plain(view.title)} · Factkeep`;
  const older = view.version !== view.newest;
  const history = h("section", { class: "history", hidden: true, "aria-label": "History" }, h("h2", {}, "History"),
    h("ol", {}, view.history.map(({ version, from, by, at, folder }) => h("li", {},
      h("a", { href: pageAddress(view.key, version === view.newest ? null : version), onclick: goTo, "aria-current": version === view.version ? "true" : null }, from === version ? `Version ${version}` : `Versions ${from} to ${version}`),
      h("span", { class: "soft small" }, folder ? broughtBy(by, folder) : byWhom(by), ", ", when(at))))));
  const turn = (event) => {
    history.hidden = !history.hidden;
    event.currentTarget.setAttribute("aria-expanded", String(!history.hidden));
  };
  yesPart.set(view);
  const held = view.properties.list;
  newValues = new Map((view.values ?? []).map((one) => [one.cite, one]));
  // `add` leaves out what is not there, and `replaceChildren` would write “false”.
  $("main").replaceChildren();
  add($("main"), [
    h("div", { class: "page-bar" }, crumbs(view.key),
      h("button", { type: "button", class: "plain", "aria-expanded": "false", onclick: turn }, "History"),
      moreOf(view)),
    history,
    view.trashed && h("div", { class: "older row" }, h("p", {}, "This page is in the trash. It is in no list, and its versions are all here."),
      view.writes && button("Bring it back", async (event) => {
        const back = await send(event, "/api/page/back", { key: view.key, saw: view.newest });
        if (!back) return;
        window.history.replaceState(null, "", inside(pageAddress(view.key)));
        open(false, () => $("main"));
      })),
    older && h("p", { class: "older" }, `This is version ${view.version}, an older version. `, h("a", { href: pageAddress(view.key), onclick: goTo }, "Show the newest")),
    h("article", { class: "page", id: "text" }, face(signOf(view.key, { icon: held.find(({ name }) => name === "icon")?.held })), h("h1", {}, h("bdi", {}, view.title)), yesPart.top(view), properties(view), changedFields(view), shown(withoutTitle(view), view.links, yesPart.isAsked(view))),
    yesPart.foot(view),
    // A table needs more room than a text.
    view.below.all > 0 && h("div", { class: "page folder" }, h("h2", {}, "Pages below"), collection.box()),
    view.under && underPage.box(view)]);
  // An address can name a question, as the ones of Today do, or a heading. When the same page is only drawn anew, the
  // reader stays where they are.
  if (jumped === state.turn) return;
  jumped = state.turn;
  const hash = named(location.hash);
  const question = hash && view.under && $(hash);
  if (question) setTimeout(() => question.focus());
  else if (hash) setTimeout(() => toHeading(hash));
}

/** Many pages begin with their own title. It stands above the page already, so here it is left out, and only here. */
function withoutTitle({ doc, title }) {
  const parts = doc.content ?? [];
  const at = parts.findIndex(({ type }) => type !== "front");
  const words = parts[at]?.type === "heading" ? parts[at].content ?? [] : [];
  // What is more than words, such as a link or a value, is said nowhere else.
  // The properties stand below the title.
  const rest = parts.filter(({ type }, place) => type !== "front" && place !== at);
  const only = words.length > 0 && words.every(({ type, marks = [] }) => type === "text" && !marks.some((mark) => ["link", "value"].includes(mark.type)));
  const same = (text) => text.replace(/\s+/g, " ").trim();
  return only && same(words.map(({ text }) => text).join("")) === same(title) ? { ...doc, content: rest } : { ...doc, content: parts.filter(({ type }) => type !== "front") };
}

/** What is known about the page, below its title. The server reads it, as it does for a table of pages. What it cannot
    read as a name and a value stands there as it is written. */
function properties(view) {
  const { properties: { list, beside }, links } = view;
  if (!list.length && !beside.length) return null;
  leads = links ?? {};
  const names = called.fields(list.map(({ name }) => name));
  const one = (text, choice) => {
    const written = /^\[\[([^[\]|]+)\]\]$/.test(text) && Object.hasOwn(leads, text) && leads[text];
    // A link that says only where it leads is called as that page.
    if (written?.to) return leading(written, h("bdi", {}, written.title));
    if (OUTSIDE.test(text) && !/\s/.test(text)) return h("a", { href: text, target: "_blank", rel: "noopener noreferrer" }, h("bdi", {}, text));
    if (choice && !text.includes("[[")) return toned(text);
    return h("bdi", {}, text === "true" ? "Yes" : text === "false" ? "No" : withLinks(text));
  };
  const value = (held, choice) => {
    if (held === null || held.length === 0) return h("span", { class: "soft" }, "Empty");
    if (Array.isArray(held)) return h("span", { class: "several" }, held.map((text) => h("span", {}, one(text, choice))));
    return typeof held === "string" ? one(held, choice) : h("span", { class: "written" }, held.as_is);
  };
  return h("section", { class: "props", "aria-label": "Properties" },
    list.length > 0 && h("dl", {}, list.map(({ name, held, choice }) => h("div", {}, h("dt", {}, names.draw(name)), h("dd", {}, value(held, choice), changedHere(view, name))))),
    beside.length > 0 && h("div", { class: "soft small beside" }, "Also written there:", h("span", { class: "written" }, beside.join("\n"))));
}

let jumped = null;

/** What stands behind the `#` of an address. Anyone can write one that is wrong. */
function named(hash) {
  try {
    return decodeURIComponent(hash.slice(1));
  } catch {
    return "";
  }
}

/** Goes to a heading of the page. It is found by its words, so no text of a page becomes an id. */
function toHeading(words) {
  const simple = (text) => text.normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
  const found = [...$("text").querySelectorAll("h2, h3, h4, h5, h6")].find((it) => simple(it.textContent) === simple(words));
  if (!found) return;
  found.tabIndex = -1;
  found.focus({ preventScroll: true });
  found.scrollIntoView({ block: "start", behavior: "instant" });
}

// ---- What still holds ----

/** The values of the page that is drawn now, by the number of their citation. */
let newValues = new Map();

/** A value that changed. A press says what it was, who changed it and when. */
function changed(shown, words, told) {
  let was = null;
  const mark = h("button", { type: "button", class: "new-value", "aria-expanded": "false", title: "This changed. Press to see what it was.", onclick: () => {
    if (was) was.hidden = !was.hidden;
    else mark.after(was = h("span", { class: "was" }, told()));
    mark.setAttribute("aria-expanded", String(!was.hidden));
  } }, words);
  return shown ? [shown, " ", mark] : mark;
}

const said = (value) => value === null ? "nothing" : typeof value === "string" ? value : Array.isArray(value) ? value.join(", ") : value.as_is;
/** Nobody knows who changed a file on a computer, so this names the program that brought it, and no person. */
const broughtBy = (by, folder) => ["from the folder ", h("bdi", {}, lastPart(folder)), ", brought by ", byWhom(by)];
const wasBy = (one) => [one.folder ? h("span", { class: "soft" }, "Changed ", broughtBy(one.by, one.folder)) : [h("span", { class: "soft" }, "Changed by "), byWhom(one.by)], ", ", one.at && when(one.at)];
const sourceOf = (one) => h("a", { href: address(one.key), onclick: follow }, h("bdi", {}, one.title ?? one.key));

const toldValue = (one) => [one.now === null ? "Nobody can tell what these words say now. " : ["It was ", h("strong", {}, h("bdi", {}, one.was)), ". "],
  "It comes from ", sourceOf(one), one.name && [", ", h("bdi", {}, one.name)], ". ", wasBy(one)];

/** The marks of properties that someone else changed: those with a line of their own, and the others. They stay until
    this person says that they saw them. */
function marksOf({ fields, properties: { list } }) {
  const hasLine = ({ name, now: is }) => is !== null && list.filter((one) => one.name === name).length === 1;
  return { here: (fields ?? []).filter(hasLine), apart: (fields ?? []).filter((one) => !hasLine(one)) };
}

/** One press is for all marks of the page, so it stands there once and says how many. */
const seenButton = (view) => button(view.fields.length === 1 ? "Seen" : `Seen all ${view.fields.length}`, async (event) => {
  if (await send(event, "/api/page/seen", { key: view.key, upto: view.upto })) await open(false, () => $("main"));
});

/** What a property was, on its own line. A press says who and when. */
function changedHere(view, name) {
  const { here, apart } = marksOf(view);
  const one = here.find((mark) => mark.name === name);
  if (!one) return null;
  const more = h("span", { class: "was", hidden: true }, wasBy(one));
  const who = one.folder ? ["the folder ", h("bdi", {}, lastPart(one.folder))] : called.words(one.by?.person ?? one.by?.agent);
  const press = h("button", { type: "button", class: "changed-by", "aria-expanded": "false", onclick: () => {
    more.hidden = !more.hidden;
    press.setAttribute("aria-expanded", String(!more.hidden));
  } }, "changed by ", who);
  return h("span", { class: "changed-here" }, ", was ", h("bdi", {}, said(one.was)), ", ", press, more, !apart.length && one === here.at(-1) && seenButton(view));
}

/** Properties that changed and have no line of their own, such as one that is gone. */
function changedFields(view) {
  const { apart } = marksOf(view);
  if (!apart.length) return null;
  const names = called.fields([...new Set([...view.properties.list, ...view.fields].map(({ name }) => name))]);
  return h("section", { class: "changed-fields", "aria-label": "Changed properties" },
    h("ul", {}, apart.map((one) => h("li", {}, h("span", { class: "soft" }, h("bdi", { title: one.name }, names.words(one.name)), " "),
      changed(null, h("bdi", {}, said(one.now)), () => ["It was ", h("strong", {}, h("bdi", {}, said(one.was))), ". ", wasBy(one)])))),
    seenButton(view));
}

/** The text never changes under the reader. The list may. */
async function freshPage(name, found) {
  await freshList(found);
  const [view, turn] = [state.view, state.turn];
  if (!found.length || found.some((one) => one.key.startsWith(`${name}/`))) {
    if (!view.below.all) return again();
    await collection.refresh();
  }
  if (view.under && (!found.length || found.some((one) => isTask(one.key)))) await underPage.refresh();
  if (!view.doc) return found.some((one) => one.key === name) ? again() : undefined;
  if (found.length && !found.some((one) => one.key === name || view.rests_on?.includes(one.key))) return;
  const { newest, moved } = await api("page", { key: name });
  // Whoever pressed a button meanwhile has a new page, and maybe a reason to read.
  if (turn !== state.turn || view !== state.view) return;
  const isNew = newest !== view.newest;
  if (!isNew && (!view.moved || JSON.stringify(moved) === JSON.stringify(view.told ?? view.moved))) return;
  view.newest = newest;
  view.told = moved;
  news(isNew ? "There is a newer version of this page." : "Something that this page rests on changed.", "Show it", () => {
    window.history.pushState(null, "", inside(pageAddress(name)));
    open(false, () => $("main"));
  });
}

// ---- The parts of a page ----

/** Where the links of the text lead that is drawn now, as the server says, and its notes that a reader does not see. */
let [leads, notes] = [{}, []];

/** All parts of a text. An HTML comment is only counted, but never left out without a word: agents read it. Whoever is
    asked for a yes sees all of it at once. */
function shown(doc, links, all = false) {
  [leads, notes] = [links ?? {}, []];
  const parts = partsOf(doc);
  const hidden = notes;
  if (!hidden.length) return parts;
  for (const note of hidden) note.hidden = !all;
  const turn = (event) => {
    const show = hidden[0].hidden;
    for (const note of hidden) note.hidden = !show;
    event.currentTarget.setAttribute("aria-expanded", String(show));
    event.currentTarget.textContent = show ? "Hide them" : "Show them";
  };
  return [h("p", { class: "hidden-notes soft small" }, `${many(hidden.length, "hidden note")} in this text, which agents read. `, h("button", { type: "button", class: "plain", "aria-expanded": String(all), onclick: turn }, all ? "Hide them" : "Show them")), parts];
}

/** Whether a text is an HTML comment and nothing more. */
function isNote(text) {
  let rest = text.trim();
  while (rest.startsWith("<!--")) {
    const end = rest.indexOf("-->", 4);
    if (end < 0) return false;
    rest = rest.slice(end + 3).trimStart();
    if (!rest) return true;
  }
  return false;
}

/** What the editor does not know, as it is written. */
function asIs(tag, text) {
  const it = h(tag, { class: "as-is" }, text);
  if (isNote(text)) {
    it.classList.add("note");
    it.hidden = true;
    notes.push(it);
  }
  return it;
}

const partsOf = (node) => (node.content ?? []).map(part);
/** Only these lead anywhere. The browser asks no other address for anything until a person presses one. */
const OUTSIDE = /^(https?:\/\/|mailto:)/i;
const SIDES = new Set(["left", "center", "right"]);

function part(node) {
  switch (node.type) {
    case "front": return asIs("pre", node.attrs.text);
    case "paragraph": return h("p", {}, line(node));
    case "heading": return h(`h${Math.min(node.attrs.level + 1, 6)}`, {}, line(node));
    case "blockquote": return h("blockquote", {}, partsOf(node));
    case "horizontalRule": return h("hr");
    case "codeBlock": return h("pre", {}, h("code", {}, (node.content ?? []).map(({ text }) => text)));
    case "bulletList": return h("ul", {}, node.content.map(item));
    case "orderedList": return h("ol", { start: node.attrs.start }, node.content.map(item));
    case "table": return wide(h("table", {}, node.content.map((row) => h("tr", {}, row.content.map(cell)))));
    default: return asIs("pre", node.attrs?.text ?? "");
  }
}

/** A table that can be wider than its page. It moves by itself, and shows that it goes on. */
function wide(table) {
  const holder = h("div", { class: "wide", tabindex: "0", role: "region", "aria-label": "Table" }, table);
  const on = h("button", { type: "button", class: "goes-on", hidden: true, title: "The table goes on to the right", "aria-label": "Show more of the table to the right", onclick: () => holder.scrollBy({ left: holder.clientWidth * .7 }) }, h("span", {}, "›"));
  const look = () => { on.hidden = holder.scrollWidth - holder.clientWidth - holder.scrollLeft < 4; };
  holder.addEventListener("scroll", look, { passive: true });
  const sizes = new ResizeObserver(look);
  sizes.observe(holder);
  sizes.observe(table);
  return h("div", { class: "wide-box" }, holder, on);
}

function item(node) {
  const { done } = node.attrs;
  if (done === null) return h("li", {}, partsOf(node));
  return h("li", { class: "to-do" }, h("input", { type: "checkbox", checked: done, disabled: true, "aria-label": done ? "Done" : "Not done" }), h("div", {}, partsOf(node)));
}

const cell = (node) => h(node.type === "tableHeader" ? "th" : "td", { class: SIDES.has(node.attrs.side) ? `to-${node.attrs.side}` : null }, node.content.map(line));

function line(node) {
  return (node.content ?? []).map((word) => {
    if (word.type === "wrap") return " ";
    if (word.type === "hardBreak") return h("br");
    const marks = word.marks ?? [];
    const isPlain = !marks.some(({ type }) => type === "code" || type === "link");
    let shown = word.type === "asIsWords" ? asIs("span", word.attrs.text) : isPlain ? withLinks(word.text) : document.createTextNode(plain(word.text));
    for (const { type, attrs } of marks) {
      if (type === "bold") shown = h("strong", {}, shown);
      else if (type === "italic") shown = h("em", {}, shown);
      else if (type === "strike") shown = h("s", {}, shown);
      else if (type === "code") shown = h("code", {}, shown);
      else if (type === "link" && OUTSIDE.test(attrs.href)) shown = h("a", { href: attrs.href, target: "_blank", rel: "noopener noreferrer", title: plain(attrs.href) }, shown);
      else if (type === "link" && Object.hasOwn(leads, attrs.href)) shown = leading(leads[attrs.href], shown);
      else if (type === "link") shown = h("span", { class: "elsewhere", title: plain(attrs.href) }, shown);
    }
    const value = newValues.get((word.marks ?? []).find(({ type }) => type === "value")?.attrs.cite);
    if (value) {
      // A link cannot hold a button.
      const isLink = word.marks.some(({ type }) => type === "link");
      shown = changed(isLink && shown, isLink ? "changed" : shown, () => toldValue(value));
    }
    return shown;
  });
}

/** Words with the links that are written as `[[Name|words]]`. The server looks for the same, in `links.rs`. */
function withLinks(text) {
  const made = [];
  let end = 0;
  for (const { 0: whole, 1: picture, 2: inner, index } of text.matchAll(/(!?)\[\[([^[\]]+)\]\]/g)) {
    const written = `[[${inner}]]`;
    if (picture || !Object.hasOwn(leads, written)) continue;
    const [name, ...words] = inner.split("|");
    const called = words.join("|").trim() || name.trim().replace(/^#/, "").replaceAll("#", " › ");
    made.push(text.slice(end, index), leading(leads[written], called));
    end = index + whole.length;
  }
  return [...made, text.slice(end)];
}

/** A link to a page of this space, or the words with what is unclear about them. */
function leading({ to, title, opens, heading, many: found, name }, words) {
  if (to) return h("a", { href: placeAddress(to, { opens }) + (heading ? `#${encodeURIComponent(heading)}` : ""), title: plain(title), onclick: goTo }, words);
  if (found) return h("a", { class: "unclear", href: `${pageAddress()}?${new URLSearchParams({ find: name })}`, title: "Several pages have this name. Choose one", onclick: goTo }, words, h("small", {}, ` (${many(found, "page")})`));
  return h("span", { class: "no-page" }, words, h("small", {}, " no page yet"));
}

return { freshList, inPages, pagesPlace, showSide, pageAddress, partsOf: shown, properties, said, sourceOf, wide, PAGES };
})();
