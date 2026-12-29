// The pages of a space: the list at the side, search and the properties of a draft. It uses the functions of `app.js` and
// `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

/** All scripts of the app share their names, so this one keeps its own to itself. */
const spacePages = (() => {

/** Addresses are written here as if there were one space. `h` and `ask` put the space before them, and `inside` does it
    for the address bar. */
const PAGES = "/pages/";
const pageAddress = (name, version) => name ? `${PAGES}${name}${version ? `?v=${version}` : ""}` : PAGES.slice(0, -1);
const api = (path, query) => ask(`/api/${path}${query ? `?${new URLSearchParams(query)}` : ""}`);

const lastPart = (name) => name.slice(name.lastIndexOf("/") + 1);
const parents = (name) => name.split("/").slice(0, -1).map((_, at, parts) => parts.slice(0, at + 1).join("/"));
const byWhom = (by) => called.who(by?.person ?? by?.agent);

/** The places that a person opened in the list, and what stands in each. */
const tree = { open: new Set([""]), known: new Map(), most: new Map(), turn: 0, seen: null };
const isOpen = (name) => tree.open.has(name);
/** So many are shown of an open place at first, so that one does not push all others away, and so many more at a press.
    The first place is the list itself. */
const [FIRST, FURTHER, PART_OF_LIST] = [8, 40, 200];
const mostOf = (place) => tree.most.get(place) ?? (place ? FIRST : PART_OF_LIST);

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
  const names = [...tree.open];
  loadTrash();
  const [found] = await Promise.all([
    Promise.all(names.map((name) => placesIn(name, Math.ceil(mostOf(name) / PART_OF_LIST)))),
    // Without them the pages can still be read.
    loadFavourites().catch(() => null),
  ]);
  if (turn !== tree.turn) return;
  names.forEach((name, at) => tree.known.set(name, found[at]));
  drawSide();
}

// These pages will go one after the other, and until then their side has the entries of the app, in its order. That one is
// in `web/app/frame/side.tsx`.
/** What stands below the pages. Each has its address, its name, its look, and what else belongs to it. */
const TEAM = [["/people", "Members", PLACE_LOOKS.people, "/agents/"], ["/tasks", "Tasks", PLACE_LOOKS.task, "/t/"], ["/journal", "Journal", PLACE_LOOKS.journal]];
/** The pages that hold for everybody stand apart from the others, and so does what agents can learn. */
const [COMPANY, POLICIES, SKILLS] = ["handbook", "policies", "skills"];
/** What has a place of its own at the side, or stands on the page of the policies or of the agents. */
const APART = [COMPANY, POLICIES, "mandates", SKILLS, "agents"];
/** What a person seldom goes to stands behind the name of the space. */
const SELDOM = [[pageAddress(), "All pages"], ["/start", "Start"], ["/", "Board", "/new"], ["/artifacts", "Artifacts", "/w/"], ["/agents", "Logins and keys"], ["/tips", "Tips"], ["/plugins", "Plugins"], ["/activity", "Activity"]];

/** Marks the place that is open. The links stay the same ones, so the keyboard does too. With a second space each
    address begins to name its own, also here. */
function markPlace(path) {
  const [, name] = /^\/w\/(.+)/.exec(path) ?? [];
  // These are read as pages, and stand where a person met them. The rule of a folder stands nowhere at the side.
  const here = !name || /[?&](stored|since|side)=/.test(location.search) ? path : name.startsWith("agents/") ? "/people" : name.startsWith(`${POLICIES}/`) ? "/trust" : name.startsWith("sys/folders/") ? null : name.startsWith("sys/drafts/") ? "/today" : path;
  for (const it of $("side").querySelectorAll("[data-at]")) {
    const [own, ...starts] = it.dataset.at.split(" ");
    it.setAttribute("href", inside(own));
    const is = here === own || starts.some((start) => here?.startsWith(start));
    if (is) it.setAttribute("aria-current", "page");
    else it.removeAttribute("aria-current");
  }
}

/** The side stands beside every page. It is made once, so whoever types or moves in it is not disturbed. */
function showSide(here) {
  if (!$("side")) {
    document.body.classList.add("sided");
    const seldom = h("ul", {}, SELDOM.map(([href, name, ...more]) => h("li", {}, h("a", { href, onclick: goTo, "data-at": [href, ...more].join(" ") }, name))));
    const row = (href, look, name, ...more) => h("div", { class: "row" }, h("a", { class: "go", href, onclick: goTo, "data-at": [href, ...more].join(" ") }, glyph(look), h("bdi", { class: "name" }, name)));
    const side = h("nav", { id: "side", "aria-label": "This space", onkeydown: (event) => { if (event.key === "Escape" && document.body.classList.contains("side-open")) toggleSide(); } },
      h("div", { class: "top" }, people.chooser(seldom), h("button", { type: "button", class: "ib", "aria-label": "Hide this list", onclick: () => { toggleSide(); $("all-pages").focus(); } }, icon("side"))),
      h("button", { type: "button", class: "nav", id: "find-row", onclick: () => lookFor() }, icon("find"), "Find"),
      me.role !== "read" && h("button", { type: "button", class: "nav", onclick: beginPage }, icon("plus"), "New page"),
      row("/today", PLACE_LOOKS.today, "Today"),
      row("/graph", PLACE_LOOKS.graph, "Graph"),
      h("div", { id: "favourites" }),
      h("div", { id: "tree" }, h("h2", {}, "Spaces"), h("div", { id: "spaces" }), h("h2", {}, "Company"), h("div", { id: "company" }), row("/trust", PLACE_LOOKS.trust, "Policies"), row("/trust?mandates", PLACE_LOOKS.mandates, "Mandates", "/trust/"), h("div", { id: "skills" })),
      h("h2", {}, "Team"), row(TEAM[0][0], TEAM[0][2], TEAM[0][1], TEAM[0][3]), TEAM.slice(1).map(([href, name, look, ...more]) => row(href, look, name, ...more)),
      h("a", { class: "nav last", href: "/trash", onclick: goTo, "data-at": "/trash" }, icon("trash"), h("span", { id: "trash" }, "Trash")));
    $("main").before(side);
    loadTree().catch((error) => error.status === 401 ? null : news(sentence(error.message)));
  }
  markPlace(here);
  drawSide();
}

/** Makes an empty page and opens it in the app, where its title is written first. Nothing in its address says one. */
async function beginPage(event) {
  const letters = [...crypto.getRandomValues(new Uint8Array(6))].map((byte) => (byte % 36).toString(36)).join("");
  const made = await send(event, "/api/page/save", { key: `untitled-${letters}`, title: "Untitled", left: [] });
  if (made) location.assign(inside(pageAddress(made.key)));
}

/** How much is in the trash. Without the answer the way to it stays. */
async function loadTrash() {
  const { total } = await api("trash", { most: 1 }).catch(() => ({ total: 0 }));
  if ($("trash")) $("trash").textContent = total ? `Trash (${total.toLocaleString("en-GB")})` : "Trash";
}

/** A narrow window has no room for it, so there it lies above the page, and only when someone wants it. */
const isNarrow = () => matchMedia("(max-width: 800px)").matches;
const isSideOpen = () => document.body.classList.contains(isNarrow() ? "side-open" : "sided") && (isNarrow() || !document.body.classList.contains("side-hidden"));
function toggleSide() {
  document.body.classList.toggle(isNarrow() ? "side-open" : "side-hidden");
  $("all-pages").setAttribute("aria-expanded", String(isSideOpen()));
  if (isSideOpen()) keepInSight();
  else $("all-pages").focus();
}

// ---- Favourites ----

/** What this person keeps at the side. Nobody else can see it. */
const kept = { all: null };

async function loadFavourites() {
  kept.all = (await api("favourites")).favourites;
  drawFavourites();
}

function drawFavourites() {
  if (!$("favourites") || !kept.all) return;
  const pressed = $("favourites").contains(document.activeElement) ? document.activeElement.getAttribute("href") : null;
  const nameOf_ = namesIn(kept.all);
  $("favourites").replaceChildren();
  add($("favourites"), !kept.all.length ? [] : [h("h2", {}, "Favourites"), h("ul", {}, kept.all.map((one) => h("li", {}, h("div", { class: "row" },
    h("a", { class: "go", href: favouriteAddress(one), onclick: goTo, title: one.key }, glyph(lookOf(one.key, one.page ?? { folder: true })), h("span", { class: "name" }, nameOf_(one)))))))]);
  if (pressed) [...$("favourites").querySelectorAll("a")].find((it) => it.getAttribute("href") === pressed)?.focus({ preventScroll: true });
  for (const it of document.querySelectorAll("#top [data-keeps]")) markStar(it);
}

const favouriteAddress = ({ key: name, page }) => agentPages.agentAddress(name) ?? placeAddress(name, page);
const markStar = (it) => it.setAttribute("aria-pressed", String(kept.all?.some((one) => one.key === it.dataset.keeps) ?? false));

function star(name) {
  const it = h("button", { type: "button", class: "ib star", "aria-label": "Favourite", title: "Keep it at the side, for you alone", "data-keeps": name, onclick: async (event) => {
    const keep = it.getAttribute("aria-pressed") !== "true";
    if (!await send(event, "/api/favourites/keep", { key: name, keep })) return;
    await loadFavourites().catch((error) => news(sentence(error.message)));
    say(keep ? "It is a favourite now." : "It is no favourite any more.");
    it.focus();
  } }, icon("star"));
  markStar(it);
  return it;
}

function drawSide() {
  const list = $("tree");
  if (!list || !tree.known.has("")) return;
  drawFavourites();
  const pressed = list.contains(document.activeElement) ? document.activeElement.dataset.name : null;
  const { places } = tree.known.get("");
  $("spaces").replaceChildren(places.length ? drawPlaces("", 1, ({ key: name }) => !APART.includes(name)) : h("p", { class: "soft small" }, "There are no pages yet."));
  $("company").replaceChildren(drawPlaces("", 1, ({ key: name }) => name === COMPANY));
  const skills = places.find(({ key: name }) => name === SKILLS);
  $("skills").replaceChildren(!skills ? "" : h("div", { class: "row" }, h("a", { class: "go", href: placeAddress(SKILLS, skills.page), onclick: goTo }, glyph(lookOf(SKILLS, skills.page ?? { folder: true })), h("bdi", { class: "name" }, skills.page?.title ?? "Skills"))));
  if (pressed) [...list.querySelectorAll("[data-name]")].find((it) => it.dataset.name === pressed)?.focus({ preventScroll: true });
  keepInSight();
}

/** Moves only the side, and only when the reader came to another page. Whoever moved it themselves looks for something. */
function keepInSight() {
  const side = $("side");
  const row = side.querySelector(".row [aria-current]");
  if (!row || !side.clientHeight || !tree.known.has("") || tree.seen === row.dataset.at) return;
  tree.seen = row.dataset.at;
  const [all, at] = [side.getBoundingClientRect(), row.getBoundingClientRect()];
  if (at.bottom > all.bottom || at.top < all.top) side.scrollTop += at.top - (all.top + all.bottom) / 2;
}

/** The names of what stands in one place. Where two would look the same, each says its own for programs too. */
function namesIn(places) {
  const names = new Map(places.map(({ key: name, page, written }) => [name, page?.title ?? called.place(name, written)]));
  const isAlike = called.alike([...names.values()]);
  return ({ key: name }) => [h("bdi", {}, names.get(name)), isAlike(names.get(name)) && h("span", { class: "soft small machine" }, " ", lastPart(name))];
}

/** Each row takes the whole width, and only what is in it begins further in, down to here. */
const DEEPEST = 8;
/** `isWanted` picks some of the first places. The rest of them is offered with the others, and not with the handbook. */
function drawPlaces(place, deep = 1, isWanted = () => true) {
  const { places: all, total } = tree.known.get(place) ?? { places: [], total: 0 };
  const most = mostOf(place);
  // A few more take less room than the words that say so.
  const places = all.length <= most + 2 ? [...all] : all.slice(0, most);
  const nameOf_ = namesIn(all);
  const more = () => {
    tree.most.set(place, most + (place ? FURTHER : PART_OF_LIST));
    drawSide();
    // The keyboard goes on with the first one that is new.
    const next = all.find((one, at) => at >= most);
    [...$("tree").querySelectorAll("a")].find((it) => it.dataset.name === `go ${next?.key}`)?.focus({ preventScroll: true });
    if (mostOf(place) > all.length && all.length < total) loadTree().catch((error) => news(sentence(error.message)));
  };
  return h("ul", {}, places.filter(isWanted).map(({ key: name, page, below, written }) => {
    const title = page?.title ?? called.place(name, written);
    const open = isOpen(name);
    const turn = () => {
      if (open) tree.open.delete(name);
      else tree.open.add(name);
      drawSide();
      if (!open) loadTree().catch((error) => news(sentence(error.message)));
    };
    return h("li", {},
      h("div", { class: `row in-${Math.min(deep, DEEPEST)}` },
        below ? h("button", { type: "button", class: "turn", "data-name": `turn ${name}`, "aria-expanded": String(open), "aria-label": `Pages below ${plain(title)}`, onclick: turn }, icon("chev")) : h("span", { class: "turn" }),
        h("a", { class: "go", href: placeAddress(name, page), "data-name": `go ${name}`, onclick: goTo, title: name }, glyph(lookOf(name, page ?? { folder: true })), h("span", { class: "name" }, nameOf_({ key: name })))),
      open && below ? drawPlaces(name, deep + 1) : null);
  }), places.length < total && (place || !isWanted({ key: COMPANY })) && h("li", {}, h("div", { class: `row in-${Math.min(deep, DEEPEST)}` }, h("span", { class: "turn" }), h("button", { type: "button", class: "nav", "data-name": `more ${place}`, onclick: more }, `${(total - places.length).toLocaleString("en")} more`))));
}

/** What the editor cannot open, such as a table or an image, is still shown by the page that knows it. */
const placeAddress = (name, page) => page && !page.opens ? address(name) : pageAddress(name);

function goTo(event) {
  document.body.classList.remove("side-open");
  $("side").querySelector(".space").open = false;
  follow(event);
}

/** Tasks and decisions are written all the time, and none of them is a page. */
const arePages = (found) => !found.length || found.some(({ key: name }) => !name.startsWith("sys/"));

async function freshList(found) {
  if (arePages(found)) await loadTree();
}

// ---- Search ----

/** So many are shown while someone types. All of them have a page of their own. */
const MOST_IN_BOX = 7;

/** Looks for pages from anywhere. The page below stays as it is. */
function lookFor(words = "") {
  if ($("find")) return;
  const list = h("div", { class: "menu" });
  let [typed, asked] = [null, 0];
  const close = () => box.close();
  const away = (event) => { close(); goTo(event); };
  const all = (text) => `${pageAddress()}?${new URLSearchParams({ find: text })}`;
  const draw = async () => {
    const [text, turn] = [input.value.trim(), ++asked];
    if (!text) return list.replaceChildren(h("p", { class: "soft small" }, "Type a word of the page that you look for."));
    const { found, total } = await askFound(text);
    if (turn !== asked) return;
    const below = document.querySelector('.under textarea[data-name="question"]');
    list.replaceChildren();
    add(list, [
      h("ul", { class: "found" }, found.slice(0, MOST_IN_BOX).map((one) => h("li", {}, foundLink(one, away)))),
      h("p", { class: "soft small", role: "status" }, total ? many(total, "page") : "No page has these words. Try fewer, or another one."),
      total > 0 && h("a", { href: all(text), onclick: away }, icon("find"), total > MOST_IN_BOX ? `Show all ${total.toLocaleString("en-GB")}` : "Show this list as a page"),
      below ? h("button", { type: "button", onclick: () => {
        close();
        below.value = input.value;
        below.dispatchEvent(new Event("input", { bubbles: true }));
        below.focus();
      } }, icon("ask"), h("span", {}, "Ask this under the open page"))
        : h("p", { class: "soft small" }, "To ask something, open the page that it is about. The box for questions stands below its text."),
    ]);
  };
  const input = h("input", { type: "search", "data-name": "find", autocomplete: "off", placeholder: "Find or ask", "aria-label": "Find a page, or ask", oninput: () => {
    clearTimeout(typed);
    typed = setTimeout(() => draw().catch((error) => error.status === 401 ? close() : list.replaceChildren(h("p", { class: "alert" }, sentence(error.message)))), 150);
  } });
  input.value = words;
  const box = h("dialog", { id: "find", "aria-label": "Find or ask", onclose: () => { clearTimeout(typed); asked++; box.remove(); }, onclick: (event) => { if (event.target === box) close(); }, onkeydown: (event) => {
    const rows = [input, ...list.querySelectorAll("a, button")];
    const at = rows.indexOf(document.activeElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key];
    if (to !== undefined && at >= 0) {
      event.preventDefault();
      rows[(to + rows.length) % rows.length].focus();
    } else if (event.key === "Enter" && at === 0) list.querySelector("a")?.click();
  } }, h("div", {}, input, list));
  document.body.append(box);
  box.showModal();
  draw().catch(() => null);
}
// The keys that people know from other programs.
document.addEventListener("keydown", (event) => {
  if (event.key.toLowerCase() !== "k" || !(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey || !$("side")) return;
  event.preventDefault();
  lookFor();
});

const askFound = async (words) => ({ words, ...await api("pages/find", { words }) });

const foundLink = ({ key: name, title, line, opens, ...page }, onclick) => h("a", { href: placeAddress(name, { opens }), title: name, onclick }, glyph(lookOf(name, page)),
  h("span", {}, h("bdi", { class: "title" }, title), h("span", { class: "soft small lies" }, parents(name).map(calledAt).join(" / ")), line && h("span", { class: "line soft small" }, line)));

// ---- One place ----

/** What a place is called. One that has a page is called as that page. */
function calledAt(place) {
  const row = tree.known.get(place.includes("/") ? place.slice(0, place.lastIndexOf("/")) : "")?.places.find((one) => one.key === place);
  return row?.page?.title ?? called.place(place, row?.written);
}

// ---- One page ----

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
    list.length > 0 && h("dl", {}, list.map(({ name, held, choice }) => h("div", {}, h("dt", {}, icon(kindOf(name, held, choice)), names.draw(name)), h("dd", {}, value(held, choice))))),
    beside.length > 0 && h("div", { class: "soft small beside" }, "Also written there:", h("span", { class: "written" }, beside.join("\n"))));
}

/** The sign of a property says what kind of value it holds. */
function kindOf(name, held, choice) {
  const [first] = [held].flat();
  if (choice) return "select";
  if (typeof first !== "string") return "text";
  if (first.startsWith("[[")) return "link";
  if (OUTSIDE.test(first)) return "link";
  if (first === "true" || first === "false") return "check";
  if (/^\d{4}-\d{2}-\d{2}/.test(first)) return "date";
  return /^-?[\d.,]+$/.test(first) ? "number" : "text";
}

// ---- The parts of a page ----

/** Where the links of the text lead that is drawn now, as the server says, and its notes that a reader does not see. */
let leads = {};

/** Only these lead anywhere. The browser asks no other address for anything until a person presses one. */
const OUTSIDE = /^(https?:\/\/|mailto:)/i;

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
function leading({ to, title, opens, heading, many: found, name, one_of: pages = [] }, words) {
  if (to) return h("a", { href: placeAddress(to, { opens }) + (heading ? `#${encodeURIComponent(heading)}` : ""), title: plain(title), onclick: goTo }, words);
  if (pages.length) {
    // One of them left the address that another one has now, so a person says which one is meant.
    const each = pages.map((page) => h("span", { class: "can-mean" }, h("a", { href: placeAddress(page.key, page), onclick: goTo }, h("bdi", {}, page.title)), " at ", h("bdi", {}, page.key)));
    return h("span", { class: "unclear" }, words, h("small", {}, ` can be ${many(found, "page")}: `, each));
  }
  if (found) return h("a", { class: "unclear", href: `${pageAddress()}?${new URLSearchParams({ find: name })}`, title: "Several pages have this name. Choose one", onclick: goTo }, words, h("small", {}, ` (${many(found, "page")})`));
  return h("span", { class: "no-page" }, words, h("small", {}, " no page yet"));
}

return { star, isSideOpen, toggleSide, freshList, showSide, pageAddress, properties };
})();
