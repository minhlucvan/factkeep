// The page of the review app. Everything it shows may have been written by a hostile agent, so text only ever
// becomes text: elements are made one by one, and nothing here turns a string into markup.
"use strict";

const SECRET = "factkeep-secret";
/** What is different when a server for a team holds this page. Its own script changes these before the page opens. */
const host = {
  headers: (secret) => ({ Authorization: `Bearer ${secret}` }),
  away: "The app has stopped. Start `factkeep review` again and open the new link.",
  /** Whether this person may comment and decide. */
  decides: true,
  /** Whether the store proves who wrote what. */
  proved: false,
  who: () => "you",
  /** How many minutes the clock of the reader is ahead of UTC. */
  offset: () => state.view.utc_offset,
  /** Finds another page than an artifact and the list of all: how to ask for it, and how to draw it. */
  place: () => null,
  /** Everything that stands in the header, if it is not the way home with a name. */
  bar: null,
  /** What else has to be known before an artifact is drawn. It ends up in `state.also`. */
  also: async () => null,
  /** More cards beside an artifact. */
  cards: () => [],
  /** Something below the title of an artifact. */
  origin: () => null,
  /** Another way to approve this artifact: `part` stands above the buttons, and `approve` does it. If it is `closed`,
      there is nothing to decide. Without one, an approval is the same for every artifact. */
  yes: () => null,
  /** What stands in place of the value of a fact, if a person can read it better than as it is stored. */
  words: () => null,
  /** Draws an artifact in another way, and says whether it did. */
  page: () => false,
  /** What stands beside an artifact, or below it, in place of the usual cards. */
  side: () => null,
  /** What stands above the title of the list of all artifacts. */
  above: () => null,
  /** Whether this evidence of an artifact is shown in another place. */
  shows: () => false,
  signedOut: () => {},
  start: () => {
    setInterval(pulse, 3000);
    enter().then(() => open(true));
  },
};
const state = { view: null, mark: null, place: null, refusing: false, hideChanges: false, stopped: false, turn: 0 };
/** Words typed and not sent, kept while the page is drawn again. */
const drafts = new Map();
/** Where each block, row and citation is on the page. */
let drawn = { blocks: new Map(), frame: null };
let urls = [];

const $ = (id) => document.getElementById(id);

// ---- Making elements ----

/** Characters that turn the reading direction around can make `txt.exe` look like `exe.txt`, and some have no shape at
    all. Show each as a mark. The two that join letters stay, because some languages and emoji need them. So does the one
    that gives an emoji its color, but only right after an emoji. */
const TURNS = /[\u00AD\u034F\u061C\u115F\u1160\u17B4\u17B5\u180B-\u180F\u200B\u200E\u200F\u202A-\u202E\u2060-\u206F\u2800\u3164\uFE00-\uFE0E\uFEFF\uFFA0\u{E0000}-\u{E0FFF}]|(?<!\p{Extended_Pictographic})\uFE0F(?!\u20E3)/gu;
const plain = (text) => String(text).replace(TURNS, (found) => "\uFFFD".repeat(found.length));
/** The beginning of a long text, with a sign that there is more. */
const start = (text, most) => text.length > most ? `${text.slice(0, most)}…` : text;

function h(tag, props, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(props ?? {})) {
    if (value === undefined || value === null || value === false) continue;
    if (name === "class") element.className = value;
    else if (name.startsWith("on")) element.addEventListener(name.slice(2), value);
    else element.setAttribute(name, value === true ? "" : name === "href" ? inside(value) : value);
  }
  add(element, children);
  return element;
}

function add(element, children) {
  for (const child of children.flat(Infinity)) {
    if (child === null || child === undefined || child === false) continue;
    element.append(child instanceof Node ? child : document.createTextNode(plain(child)));
  }
}

function svg(tag, props, ...children) {
  const element = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [name, value] of Object.entries(props)) {
    if (name.startsWith("on")) element.addEventListener(name.slice(2), value);
    else element.setAttribute(name, name === "href" ? inside(value) : value);
  }
  add(element, children);
  return element;
}

/** The space that this page is about, such as `/s/3fa9`. It is empty if the browser knows only one. */
let SPACE = /^\/s\/[^/]+/.exec(location.pathname)?.[0] ?? "";
/** The address of the page without its space. */
const pathHere = () => location.pathname.slice(SPACE.length) || "/";
/** The same address in the space of this page. One that names a space already stays as it is. */
const inside = (path) => (path.startsWith("/") && !path.startsWith("/s/") ? SPACE + path : path);

const button = (label, act, props) => h("button", { type: "button", class: "button", onclick: act, ...props }, label);
const key = (name) => h("span", { class: "key" }, name);
const many = (count, one, more) => `${count} ${count === 1 ? one : more ?? one + "s"}`;

/** Dates are shown in the time zone of the store, not of the browser. A public date is the end of a day, and in another
    zone it would be another day. */
const dates = new Intl.DateTimeFormat("en-GB", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });
const when = (text) => h("time", { datetime: text, title: text }, dates.format(new Date(Date.parse(text) + host.offset(new Date(text)) * 60000)));

/** A date that a fact gives is the end of a day or its beginning, where the store is. Elsewhere it is another day. */
const dated = (text) => h("time", { datetime: text, title: text }, dates.format(new Date(Date.parse(text) + (state.view.utc_offset ?? 0) * 60000)));

const address = (name, version) => `/w/${name}${version ? `?v=${version}` : ""}`;
const go = (name, version, ...children) =>
  h("a", { href: address(name, version), onclick: follow }, children.length ? children : key(name));

function follow(event) {
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.button) return;
  event.preventDefault();
  // The `href` of a link in a drawing is an object, so this reads what was written.
  // It can be older than the second space, and then it names none.
  const to = inside(event.currentTarget.getAttribute("href"));
  if (host.isElsewhere?.(to)) return location.assign(to);
  history.pushState(null, "", to);
  open(true);
}

// ---- Asking the app ----

async function ask(path, body, raw, secret = localStorage.getItem(SECRET) ?? "", signal = undefined) {
  const headers = host.headers(secret);
  if (body) headers["Content-Type"] = "application/json";
  let answer;
  try {
    answer = await fetch(inside(path), { method: body ? "POST" : "GET", headers, body: body && JSON.stringify(body), signal });
  } catch {
    throw Object.assign(new Error(host.away), { away: true });
  }
  if (answer.ok) return raw ? answer.blob() : answer.json();
  if (answer.status === 401) host.signedOut();
  const more = await answer.json().catch(() => ({ problem: `the app answered ${answer.status}` }));
  throw Object.assign(new Error(more.problem ?? more.message), { status: answer.status, more });
}

/** Runs what the person asked for, then shows the result or the reason it failed. */
async function act(path, body, done) {
  try {
    await quietly(ask(path, body));
    say(done);
    return true;
  } catch (error) {
    if (error.status === 409) {
      news(sentence(error.message), "Open it again", () => open(false, () => $("main")));
      // This says already that something changed, and why it matters.
      state.mark = null;
    } else news(error.message);
    return false;
  }
}

const running = new Set();

/** News waits until this is over. Otherwise the page would offer a person their own act as something new. */
function quietly(work) {
  // Whoever waits for the work goes on first, and may begin the next, such as drawing the page.
  const over = work.then(() => null, () => null).then(() => new Promise((done) => setTimeout(done))).then(() => running.delete(over));
  running.add(over);
  return work;
}

function say(text) {
  $("said").textContent = text;
}

function news(text, label, action) {
  const bar = $("news");
  bar.replaceChildren(h("span", {}, text));
  bar.append(button(label ?? "Close", () => { bar.hidden = true; action?.(); }));
  bar.hidden = false;
}

// ---- Opening ----

/** Any page can link here with a false secret. So a new one is kept only when the app accepts it: otherwise that link
    would sign the person out. */
async function enter() {
  const secret = /^#open=([0-9a-f]{64})$/.exec(location.hash)?.[1];
  if (!secret) return;
  history.replaceState(null, "", location.pathname + location.search);
  const accepted = await ask("/api/pulse", null, false, secret).then(() => true, (error) => error.status !== undefined && error.status !== 401);
  if (accepted) localStorage.setItem(SECRET, secret);
}

/** Draws the page again. What had the focus is gone then, so `focus` says where a keyboard goes on. */
function open(fresh, focus) {
  return quietly(openNow(fresh, focus));
}

async function openNow(fresh, focus = () => fresh ? $("main") : null) {
  const turn = ++state.turn;
  const path = pathHere();
  const name = path.startsWith("/w/") ? path.slice(3) : null;
  const asked = new URLSearchParams(location.search);
  const place = host.place(path, asked);
  if (fresh) Object.assign(state, { place: null, refusing: false, hideChanges: false });
  try {
    const query = new URLSearchParams({ key: name ?? "" });
    if (asked.has("v")) query.set("version", asked.get("v"));
    if (asked.has("since")) query.set("since", asked.get("since"));
    const [view, also] = await Promise.all([place ? place.ask() : ask(name ? `/api/artifact?${query}` : "/api/home"), name && host.also(name)]);
    // Two versions side by side need the whole of the older one.
    const old = name && asked.has("side") && view.since ? await ask(`/api/artifact?${new URLSearchParams({ key: name, version: view.since })}`) : null;
    if (turn !== state.turn) return;
    $("news").hidden = true;
    Object.assign(state, { view, also, mark: view.mark ?? null, stopped: false });
    urls.forEach((url) => URL.revokeObjectURL(url));
    urls = [];
    state.old = old;
    state.shown = location.href;
    if (place) place.draw(view);
    else if (name) drawArtifact(view);
    else drawHome(view);
    if (fresh) scrollTo(0, 0);
    focus()?.focus({ preventScroll: true });
  } catch (error) {
    if (turn !== state.turn) return;
    if (!error.status) console.error(error);
    header();
    $("main").replaceChildren(h("p", { class: "empty" }, sentence(error.message)));
  }
}

const sentence = (text) => text.charAt(0).toUpperCase() + text.slice(1) + (/[.!?]$/.test(text) ? "" : ".");

/** `parts` is for a host that has a bar of its own. */
function header(name, parts) {
  document.title = name ? `${plain(name)} · Factkeep` : "Factkeep";
  const pressed = $("top").contains(document.activeElement) ? document.activeElement.getAttribute("aria-label") : null;
  $("top").replaceChildren();
  add($("top"), host.bar ? host.bar(name, parts) : [h("a", { class: "home", href: "/", onclick: follow }, "Factkeep"), name && h("span", { class: "where" }, h("bdi", {}, name))]);
  // The page is drawn again for each change, and the keyboard stays where it was.
  if (pressed) [...$("top").querySelectorAll("[aria-label]")].find((it) => it.getAttribute("aria-label") === pressed)?.focus({ preventScroll: true });
}

/** Asks whether anything changed, and offers it. The text never changes under the reader. */
async function pulse() {
  while (running.size) await Promise.all(running);
  if (document.hidden || state.mark === null) return;
  const turn = state.turn;
  try {
    const of = state.view?.key;
    const { mark } = await ask(of ? `/api/pulse?${new URLSearchParams({ key: of })}` : "/api/pulse");
    if (turn !== state.turn || mark === state.mark) return;
    if (running.size) return pulse();
    state.mark = mark;
    news(of ? "Something about this artifact changed." : "There is something new.", "Show it", () => {
      const older = new URLSearchParams(location.search).has("v");
      if (older) history.pushState(null, "", inside(address(of)));
      open(false, () => $("main"));
    });
  } catch (error) {
    if (!state.stopped) news(error.message);
    state.stopped = true;
  }
}

// ---- Home ----

function drawHome(view) {
  header();
  view.artifacts.sort((one, two) => two.recorded_at.localeCompare(one.recorded_at));
  const waits = (artifact) => !artifact.aside && artifact.standing === "waiting" && !artifact.moved.length && !artifact.needs_no_yes;
  const kept = (artifact) => !artifact.aside && artifact.needs_no_yes && !artifact.moved.length;
  const good = (artifact) => !artifact.aside && artifact.standing === "approved" && !artifact.moved.length;
  const passed = (artifact) => !artifact.aside && artifact.standing === "accepted" && !artifact.moved.length;
  const groups = [
    host.decides ? ["Waiting for you", view.artifacts.filter(waits), "Nothing waits for you."] : ["Waiting for a person", view.artifacts.filter(waits), "Nothing waits for a person."],
    ["Waiting for an agent", view.artifacts.filter((artifact) => !artifact.aside && !waits(artifact) && !good(artifact) && !passed(artifact) && !kept(artifact)), null],
    ["Approved", view.artifacts.filter(good), null],
    ["Accepted under a mandate, and approved by nobody", view.artifacts.filter((artifact) => passed(artifact) && !kept(artifact)), null],
    ["From a folder, and no yes is needed", view.artifacts.filter(kept), null],
    ["Set aside by an agent", view.artifacts.filter((artifact) => artifact.aside), null],
  ];
  const lists = h("div");
  const draw = (wanted) => {
    const fits = (artifact) => `${artifact.title ?? ""} ${artifact.key}`.toLowerCase().includes(wanted);
    lists.replaceChildren(...groups.flatMap(([name, artifacts, none]) => {
      const shown = artifacts.filter(fits);
      if (!shown.length && !(none && !wanted)) return [];
      const list = h("ul", { class: "rows" });
      grow(list, shown, artifactRow);
      return [h("h2", {}, name, " ", h("span", { class: "soft" }, shown.length)), shown.length ? list : h("p", { class: "soft" }, none)];
    }));
    if (wanted && !lists.hasChildNodes()) lists.append(h("p", { class: "empty" }, "No artifact has this in its name."));
  };
  draw("");
  const find = view.artifacts.length > 5 && h("input", {
    class: "find", type: "search", placeholder: "Find an artifact", "aria-label": "Find an artifact",
    oninput: (event) => draw(event.target.value.trim().toLowerCase()),
  });
  // Whoever comes for the facts gets them first. A jump down to them would miss, because long lists grow on the way.
  const wanted = new URLSearchParams(location.search).has("facts");
  const facts = view.facts_total > 0 && h("details", { class: "facts", open: wanted ? true : null },
    h("summary", {}, `${many(view.facts_total, "fact needs", "facts need")} attention`),
    h("ul", { class: "rows" }, view.facts.map(factRow)),
    view.facts_total > view.facts.length && h("p", { class: "soft small" }, `The first ${view.facts.length} are shown.`));
  const empty = !view.artifacts.length && h("p", { class: "empty" },
    "No artifacts yet. When an agent makes a document, a table or a page, it appears here for you to review.");
  $("main").replaceChildren(h("div", { class: "home-page" }, host.above() ?? "", h("h1", { class: "unseen" }, "Artifacts"), cannotRead(view, "An artifact that waits for you may be missing here.") || "", wanted && facts || "", find || "", empty || lists, !wanted && facts || ""));
}

/** Facts that the store holds and cannot read, each with the fix. The words come from files, so they are only text. */
function cannotRead(view, so) {
  if (!view.cannot_read_total) return null;
  return h("section", { class: "alert bad unread", "aria-label": "Cannot be read" },
    h("p", {}, h("strong", {}, `${many(view.cannot_read_total, "fact")} cannot be read.`), ` ${so}`),
    h("ul", { class: "list" }, view.cannot_read.map((bad) => h("li", {}, key(bad.key), ": ", h("bdi", {}, bad.problem)))),
    view.cannot_read_total > view.cannot_read.length && h("p", {}, `The first ${view.cannot_read.length} are shown.`));
}

function artifactRow(artifact) {
  const stale = artifact.moved.length > 0;
  const [name, label] = artifact.unchecked ? ["moved", "Cannot be checked"] : stale ? ["moved", artifact.standing === "approved" ? "Approved, no longer holds" : "No longer holds"]
    : { waiting: ["waiting", artifact.before ? "New version" : "New"], approved: ["approved", "Approved"], accepted: ["accepted", "Accepted under a mandate"], refused: ["refused", "Refused"] }[artifact.standing];
  return h("li", {}, h("a", { href: address(artifact.key), onclick: follow },
    h("bdi", { class: "name" }, artifact.title || artifact.key), h("span", { class: `state ${name}` }, label),
    h("span", { class: "about" }, key(artifact.key), h("span", {}, `${artifact.kind}, version ${artifact.version}`), when(artifact.recorded_at),
      artifact.aside && h("span", {}, `marked ${artifact.aside}`),
      artifact.open > 0 && h("span", {}, many(artifact.open, "open comment")),
      stale && !artifact.unchecked && h("span", { class: "warn" }, many(artifact.moved.length, "source"), artifact.moved.length === 1 ? " moved or is gone" : " moved or are gone"),
      artifact.weak.length > 0 && h("span", { class: "warn" }, "rests on a wrong or disputed fact"),
      artifact.ignored > 0 && h("span", { class: "warn" }, many(artifact.ignored, "unconfirmed decision")))));
}

const factRow = (fact) => h("li", {}, h("a", { href: address(fact.key), onclick: follow },
  h("bdi", { class: "name" }, key(fact.key)), h("bdi", {}, start(fact.value, 60)),
  h("span", { class: "about" }, h("span", {}, fact.reasons.join("; ")))));

// ---- Long lists ----

/** Adds items in parts as the reader comes near the end. Returns a way to reach one at once. */
function grow(parent, items, make, part = 150) {
  let next = 0;
  const end = h(parent.tagName === "TBODY" ? "tr" : parent.tagName === "UL" ? "li" : "div", { "aria-hidden": "true" });
  const more = (until) => {
    const batch = document.createDocumentFragment();
    while (next < until && next < items.length) batch.append(make(items[next], next++));
    if (end.isConnected || end.parentNode) end.before(batch);
    else parent.append(batch);
    if (next >= items.length) {
      end.remove();
      watch.disconnect();
    }
  };
  const watch = new IntersectionObserver((seen) => {
    if (!seen.some((entry) => entry.isIntersecting)) return;
    more(next + part);
    // Still in view after this part: look again.
    if (end.parentNode) { watch.unobserve(end); watch.observe(end); }
  }, { rootMargin: "1200px" });
  more(part);
  if (next < items.length) {
    parent.append(end);
    watch.observe(end);
  }
  return (index) => { if (index >= next) more(index + part); };
}

// ---- An artifact ----

function drawArtifact(view) {
  if (host.page(view)) return;
  header(view.title ?? view.key);
  drawn = { blocks: new Map(), frame: null };
  const old = view.version !== view.latest;
  const sheet = h("article", { class: `sheet${state.hideChanges ? " hide-changes" : ""}`, "aria-label": "The artifact" });
  add(sheet, [
    h("h1", { class: "title" }, h("bdi", {}, view.title ?? view.key)),
    view.title_cut && h("p", { class: "alert" }, "This is only the beginning of the title. Read all of it under “Everything that is stored”."),
    h("p", { class: "about" }, key(view.key), h("span", {}, `${view.kind}, version ${view.version}${old ? ` of ${view.latest}` : ""}`),
      when(view.recorded_at),
      view.cites?.some((cite) => cite.spot && !cite.spot.element) && h("span", {}, h("span", { class: "sample" }, "Underlined"), " places have a source")),
    host.origin(view),
    termsOf(view),
    old && h("p", { class: "changes" }, h("span", {}, `You are reading an old version.`), go(view.key, null, `Open version ${view.latest}`)),
    changeBar(view, sheet),
    alsoChanged(view),
    view.value !== undefined && (host.words(view) ?? h("p", { class: "value" }, view.value)),
    view.value_cut && h("p", { class: "alert" }, "This is only the beginning of the value. Read all of it under “Everything that is stored”."),
    view.kind === "fact" && view.evidence.length > 0 && evidence(view.evidence, Infinity),
  ]);
  body(sheet, view);
  add(sheet, [leftOut(view), behind(view), stored(view)]);
  sheet.append(h("p", { class: "unseen" }, "End of the artifact."));
  const side = h("aside", { "aria-label": "Review" });
  $("main").replaceChildren(h("div", { class: "artifact-page" }, sheet, side), dock(view));
  openFirst(view);
  drawSide();
}

const KNOWN = { observed: "read from a live system", extracted: "copied from a document", derived: "worked out from other facts", asserted: "someone said so" };
const during = ({ from, until }) => [from && ["from ", dated(from)], from && until && " ", until && ["until ", dated(until)]];

/** What a fact says about itself besides its value. An approval covers all of it.

    An artifact stays `proposed` after a person approved it, so beside the decision that word would only confuse. It
    stands under “Everything that is stored”. A word that warns is always here. */
const termsOf = ({ kind: is, terms: { status, kind, valid, public_at, due } }) => h("dl", { class: "terms", "aria-label": "What it says about itself" }, [
  (is === "fact" || !["proposed", "supported"].includes(status)) && ["Status", status], ["Where it comes from", KNOWN[kind] ?? kind], valid && ["True", during(valid)],
  public_at && ["Public since", dated(public_at)], due && ["Look again by", dated(due)],
].filter(Boolean).map(([name, value]) => h("div", {}, h("dt", {}, name), h("dd", {}, value))));

/** What changed besides the text. It stands above the artifact, because the text gives no sign of it. */
function alsoChanged(view) {
  if (view.since === null) return null;
  const row = ({ name, was, now }) => [h("dt", {}, name), h("dd", {}, was && h("del", {}, h("bdi", {}, was)), was && " ", now ? h("ins", {}, h("bdi", {}, now)) : " nothing now")];
  return [
    view.not_compared && h("p", { class: "alert bad" }, `${sentence(view.not_compared)} Read all of it before you decide.`),
    view.also?.length > 0 && h("section", { class: "also", "aria-label": "Also changed" }, h("h2", {}, `Also changed since version ${view.since}`), h("dl", {}, view.also.map(row))),
  ];
}

const leftOut = (view) => view.left_out?.length > 0 && h("p", { class: "alert bad" },
  "The source of this document holds words that are not shown above: ", h("bdi", {}, view.left_out.join(" ")), view.left_out.length >= 50 ? " and maybe more." : ".");

/** The words and the evidence that the agent gave with an artifact. An approval covers them too. */
function behind(view) {
  const given = view.evidence.filter((item) => !host.shows(item));
  if (view.kind === "fact" || !(view.text || given.length)) return null;
  return h("section", { class: "behind", "aria-label": "What the agent added" }, h("h2", {}, "What the agent added"),
    view.text && h("p", { class: "words" }, view.text), given.length > 0 && evidence(given, Infinity));
}

/** The whole fact as it is stored, for whoever wants to see what the page leaves out or draws in its own way. */
function stored(view) {
  const text = h("pre", { class: "stored", tabindex: "0", "aria-label": "The stored fact" });
  const box = h("details", { class: "all", ontoggle: async () => {
    if (!box.open || text.hasChildNodes()) return;
    try {
      const whole = await (await ask(`${contentOf(view)}&all=1`, null, true)).text();
      add(text, [start(whole, 200000)]);
      if (whole.length > 200000) text.before(h("p", { class: "alert" }, "This is only the beginning. Download it to read the rest."));
    } catch (error) {
      news(error.message);
    }
  } }, h("summary", {}, "Everything that is stored"), text, save(view, `${view.key.replaceAll("/", "-")}-version-${view.version}.json`, "&all=1"));
  return box;
}

function changeBar(view, sheet) {
  const page = view.source ?? null;
  const changed = page ? page.lines : (view.blocks ?? []).filter((block) => block.change);
  if (!view.since || view.unreadable || view.too_large) return null;
  const { act, act_by } = view.versions.find((version) => version.version === view.since) ?? {};
  const about = act ? `, which ${host.who(act_by)} ${act === "approve" ? "approved" : "refused"}` : "";
  const compared = `version ${view.since}${about}`;
  if (view.kind === "file") return h("p", { class: "changes" }, h("span", {}, "Files are not compared. "), go(view.key, view.since, `Open version ${view.since}`));
  if (!changed.length) {
    const none = view.not_compared ? `This version comes after ${compared}.` : view.also.length ? `The text is the same as in ${compared}.` : `Nothing changed since ${compared}.`;
    return h("p", { class: "changes" }, h("span", {}, none), sideLink(view));
  }
  const count = page ? page.total : changed.reduce((sum, block) => sum + changesIn(block), 0);
  const toggle = h("button", { type: "button", class: "plain", "aria-pressed": String(state.hideChanges), onclick: () => {
    state.hideChanges = sheet.classList.toggle("hide-changes");
    toggle.textContent = state.hideChanges ? "Show changes" : "Hide changes";
    toggle.setAttribute("aria-pressed", String(state.hideChanges));
  } }, state.hideChanges ? "Show changes" : "Hide changes");
  return h("p", { class: "changes" }, h("span", {}, h("strong", {}, many(count, page ? "changed line" : view.kind === "folder" ? "changed file" : "change")), ` since ${compared}`),
    !page && h("button", { type: "button", class: "plain", onclick: () => nextChange() }, "Next change"), !page && !state.old && toggle, sideLink(view));
}

/** Puts both versions beside each other, or goes back to one with its changes marked. */
function sideLink(view) {
  const query = new URLSearchParams(location.search);
  if (state.old) query.delete("side");
  else query.set("side", "1");
  query.set("since", view.since);
  return h("a", { href: `${location.pathname}?${query}`, onclick: follow }, state.old ? "One below the other" : "Side by side");
}

/** A changed file has another hash and mostly another size. That is one change. */
const filesChanged = (block) => new Set((block.cells ?? []).map(([row]) => row)).size + (block.new_rows?.length ?? 0) + (block.gone_rows?.length ?? 0);
const changesIn = (block) => state.view.kind === "folder" ? filesChanged(block) : block.shape !== "table" || block.change !== "changed" ? 1
  : (block.reordered ? 1 : 0) + block.cells.length + block.new_rows.length + block.gone_rows.length + block.new_columns.length + block.gone_columns.length;

function body(sheet, view) {
  if (view.unreadable) return sheet.append(h("p", { class: "alert bad" }, sentence(view.unreadable)));
  if (view.too_large) {
    const size = `${(view.too_large / 1048576).toFixed(1)} MB`;
    return sheet.append(h("p", {}, `This artifact is ${size}, which is too large to show here.`), save(view, "artifact.txt"));
  }
  if (state.old && sideBySide(sheet, view, state.old)) return;
  if (view.file) return drawFile(sheet, view);
  if (view.frame) return drawFrame(sheet, view);
  const cites = placesByBlock(view.cites, (cite) => ({ cite, moved: sourceFor(cite.key)?.moved }));
  const said = placesByBlock(view.comments.filter((comment) => comment.open), (comment) => ({ comment }));
  const holder = h("div");
  sheet.append(holder);
  drawn.reach = grow(holder, view.blocks, (block) => drawBlock(block, cites.get(block.n) ?? [], said.get(block.n) ?? []));
  if (!view.blocks.length && view.kind !== "fact") holder.append(h("p", { class: "empty" }, "This artifact is empty."));
  if (view.kind === "folder") sheet.append(h("section", { id: "opened", "aria-label": "The open file", tabindex: "-1", hidden: true }));
}

// ---- Two versions side by side ----

/** Draws the older version on one side. Each part stands beside the one that took its place. */
function sideBySide(sheet, view, old) {
  if (old.unreadable || old.too_large) {
    sheet.append(h("p", { class: "alert bad" }, `Version ${old.version} cannot be shown beside this one: ${old.unreadable ?? "it is too large"}.`));
    return false;
  }
  const both = h("div", { class: "beside" });
  const pair = (left, right, change) => h("div", { class: `pair${change ? "" : " alike"}` }, h("div", { class: "before", "data-name": `Version ${old.version}` }, left), h("div", { class: "after", "data-name": `Version ${view.version}` }, right));
  both.append(h("div", { class: "pair names" }, h("h2", {}, `Version ${old.version}`), h("h2", {}, `Version ${view.version}`)));
  sheet.append(both);
  if (view.file || view.frame || old.file || old.frame) {
    // The page keeps the frame that was drawn last, which is the one that citations point into.
    const [left, right] = [h("div"), h("div")];
    both.append(pair(left, right, true));
    whole(left, old);
    whole(right, view);
    return true;
  }
  const cites = placesByBlock(view.cites, (cite) => ({ cite, moved: sourceFor(cite.key)?.moved }));
  const said = placesByBlock(view.comments.filter((comment) => comment.open), (comment) => ({ comment }));
  // The older version has its own changes marked, against the one before it. Here they mean nothing.
  const clean = ({ change, was, ins, cells, new_rows, gone_rows, new_columns, gone_columns, reordered, drawn_before, other_table, ...block }) => block;
  const before = old.blocks.filter((block) => block.change !== "gone").map(clean);
  let next = 0;
  const pairs = view.blocks.map((block) => ({ block, was: block.change === "new" ? null : before[next++] }));
  if (next !== before.length) {
    both.remove();
    sheet.append(h("p", { class: "alert" }, "These two versions cannot be put side by side, because too much moved. The changes are marked below."));
    return false;
  }
  const words = ({ block, was }) => {
    if (!was) return null;
    return drawBlock({ ...was, out: block.was?.text === was.text ? block.was.del : [] }, [], [], before);
  };
  drawn.reach = grow(both, pairs, (both_) => pair(words(both_), both_.block.change === "gone" ? null : drawBlock({ ...both_.block, was: undefined }, cites.get(both_.block.n) ?? [], said.get(both_.block.n) ?? []), both_.block.change));
  if (view.kind === "folder") sheet.append(h("section", { id: "opened", "aria-label": "The open file", tabindex: "-1", hidden: true }));
  return true;
}

function whole(side, view) {
  if (view.file) return drawFile(side, view);
  if (view.frame) return drawFrame(side, { ...view, source: null });
  grow(side, view.blocks.filter((block) => block.change !== "gone"), (block) => drawBlock({ ...block, change: undefined, was: undefined, ins: undefined }, [], [], view.blocks));
}

// ---- Files of a folder ----

/** The file that says what a folder is, by the names that agents and skills give it. */
const FIRST = ["AGENTS.md", "SKILL.md", "README.md"];

/** A folder is a list of names and hashes, and says nothing to a person. So its words are open from the start. */
function openFirst(view) {
  if (view.kind !== "folder" || !$("opened")) return;
  const rows = view.blocks[0]?.rows ?? [];
  const at = FIRST.map((name) => rows.findIndex(([path]) => path === name)).find((row) => row >= 0);
  if (at !== undefined) openFile(rows[at][0], at, true);
}

/** Shows one file below the list. A comment is about the whole file, because a place inside it has no name yet. */
async function openFile(path, row, quiet) {
  const view = state.view;
  const place = $("opened");
  const query = new URLSearchParams({ key: view.key, version: view.version, path, ...(view.since === null ? {} : { since: view.since }) });
  const table = view.blocks[0];
  const head = [
    h("h2", {}, h("bdi", {}, path)),
    h("p", { class: "changes" }, host.decides && button("Comment on this file", () => {
      pick(cellPlace(table, row, 0), path, reveal({ block: table.n, row, column: 0 }));
      focusWords();
    }), button("Close", () => { place.hidden = true; reveal({ block: table.n, row, column: 0 })?.focus({ preventScroll: true }); })),
  ];
  place.hidden = false;
  place.replaceChildren(...head, h("p", { class: "soft" }, "Opening…"));
  place.dataset.path = path;
  let found;
  try {
    found = await ask(`/api/file?${query}`);
  } catch (error) {
    found = { problem: error.message };
  }
  // Another file, or another page, was opened meanwhile.
  if ($("opened") !== place || place.dataset.path !== path) return;
  place.replaceChildren(...head);
  if (found.problem) add(place, [h("p", { class: "alert bad" }, sentence(found.problem))]);
  else drawOpened(place, { ...view, path, source: found.source, title: path }, found);
  // Nobody asked for this one, so the page stays where it is.
  if (quiet) return;
  place.scrollIntoView({ block: "start" });
  place.focus({ preventScroll: true });
  say(`${plain(path)} is open.`);
}

function drawOpened(place, view, file) {
  const change = { new: `This file is not in version ${view.since}.`, changed: `This file changed since version ${view.since}.` }[file.change];
  add(place, [
    change ? h("p", { class: "soft" }, change) : view.since !== null && h("p", { class: "soft" }, `This file is the same as in version ${view.since}.`),
    file.not_compared && h("p", { class: "alert bad" }, `${sentence(file.not_compared)} Read all of it before you decide.`),
  ]);
  if (file.show === "frame") {
    drawFrame(place, view);
    place.append(h("p", { class: "soft small" }, "Other files of the folder, such as its styles, are not loaded into it."));
  } else if (file.show === "image") drawPicture(place, view, "an image");
  else if (file.show === "text") {
    const holder = h("div", { class: "file" });
    place.append(holder);
    grow(holder, file.blocks, (block) => drawBlock(block, [], [], file.blocks));
    add(place, [leftOut(file)]);
  } else place.append(h("p", {}, file.too_large ? "This file is too large to show here." : "This file cannot be shown here. Download it to look at it."));
  place.append(save(view, view.path));
}

function placesByBlock(items, make) {
  const found = new Map();
  for (const item of items) {
    if (item.spot?.block === undefined) continue;
    if (!found.has(item.spot.block)) found.set(item.spot.block, []);
    found.get(item.spot.block).push({ ...item.spot, at: item.at, ...make(item) });
  }
  return found;
}

/** `file` holds the blocks of an open file of a folder. Nothing in it can be picked. */
function drawBlock(block, cites, said, file) {
  const gone = block.change === "gone";
  const change = block.change ? ` is-${block.change}` : "";
  const extra = block.shape === "heading" ? ` level-${Math.min(block.level, 3)}` : block.shape === "item" ? ` depth-${Math.min(block.depth, 4)}` : "";
  const element = h("div", { class: `block ${block.shape}${extra}${change}`, tabindex: gone ? null : "-1", role: block.shape === "heading" ? "heading" : null, "aria-level": block.shape === "heading" ? Math.min(block.level + 1, 6) : null });
  const known = { element, block };
  if (block.shape === "table") known.reach = drawTable(element, block, cites, said, file);
  else if (block.shape === "chart") {
    drawChart(element, block, file);
    if (block.drawn_before) element.append(h("p", { class: "soft small" }, `Before, it was drawn as ${block.drawn_before}.`));
    if (block.other_table) element.append(h("p", { class: "soft small" }, "Before, it showed another table."));
  }
  else if (block.shape === "rule") element.setAttribute("role", "separator");
  else {
    const ranges = [...block.marks.map(([start, end, kind, link]) => ({ start, end, kind, link })),
      ...(block.ins ?? []).map(([start, end]) => ({ start, end, kind: "ins" })),
      ...(block.out ?? []).map(([start, end]) => ({ start, end, kind: "mark" })),
      ...said.map((place) => ({ ...place, kind: "said" })), ...cites.map((place) => ({ ...place, kind: "cite" }))];
    const text = h(block.shape === "code" ? "pre" : gone ? "del" : "div", { class: "text" }, inline(block.text, ranges));
    known.text = text;
    if (block.shape === "item") element.append(h("span", { class: "marker", "aria-hidden": "true" }, block.marker));
    if (block.problem) element.append(h("p", { class: "alert" }, `This chart cannot be drawn: ${block.problem}.`));
    element.append(text);
  }
  if (!gone && !file && block.n !== undefined) drawn.blocks.set(block.n, known);
  if (!block.was) return element;
  const was = inline(block.was.text, block.was.del.map(([start, end]) => ({ start, end, kind: "mark" })));
  const both = document.createDocumentFragment();
  both.append(h("div", { class: "was" }, h("span", { class: "unseen" }, "Before: "), h("del", {}, was)), element);
  return both;
}

/** Cuts a text at every start and end, and wraps each piece in what covers it. */
function inline(text, ranges) {
  const cuts = new Set([0, text.length]);
  const starts = new Map();
  for (const range of ranges) {
    cuts.add(range.start).add(range.end);
    if (!starts.has(range.start)) starts.set(range.start, []);
    starts.get(range.start).push(range);
  }
  const places = [...cuts].sort((one, two) => one - two);
  const opened = new Set();
  let active = [];
  return places.slice(0, -1).map((start, index) => {
    active = active.filter((range) => range.end > start).concat(starts.get(start) ?? []);
    const piece = text.slice(start, places[index + 1]);
    const has = (kind) => active.find((range) => range.kind === kind);
    let node = document.createTextNode(plain(piece));
    for (const kind of ["code", "s", "em", "strong", "ins", "mark"]) if (has(kind)) node = h(kind, {}, node);
    if (has("said")) node = h("span", { class: "said" }, node);
    const cite = has("cite");
    const link = has("link");
    if (cite) {
      const first = !opened.has(cite);
      opened.add(cite);
      node = h("button", { type: "button", class: `cite${cite.moved ? " moved" : ""}`, tabindex: first ? null : "-1", title: cite.moved ? "Its source moved" : "Show its source",
        onclick: (event) => pick(cite.at, text.slice(cite.start, cite.end), event.currentTarget) }, node, cite.moved && first && h("span", { class: "unseen" }, " (its source moved)"));
    } else if (link) {
      node = h("a", { href: link.link, target: "_blank", rel: "noopener noreferrer", title: plain(link.link) }, node);
    }
    return node;
  });
}

// ---- Tables ----

const looksLikeNumber = (text) => /^[-−(]?[$€£¥₫]?\s?[\d.,]+\s?[%)]?$/.test(text.trim());

function drawTable(element, block, cites, said, file) {
  const { columns, rows } = block;
  const files = !file && state.view.kind === "folder";
  if (files) element.classList.add("files");
  const sample = rows.slice(0, 50);
  const number = columns.map((_, column) => {
    const filled = sample.map((row) => row[column]).filter((text) => text.trim());
    return filled.length > 0 && filled.every(looksLikeNumber);
  });
  const at = (row, column) => `${row}:${column}`;
  const by = (places) => new Map(places.map((place) => [at(place.row, place.column), place]));
  const [cited, spoken] = [by(cites), by(said)];
  const before = new Map((block.cells ?? []).map(([row, column, was]) => [at(row, column), was]));
  const fresh = new Set(block.new_rows ?? []);
  const isNew = new Set(block.new_columns ?? []);
  const make = (row, index) => h("tr", { class: fresh.has(index) ? "new" : null }, row.map((text, column) => {
    const place = cited.get(at(index, column));
    const was = before.get(at(index, column));
    const classes = ["cell", number[column] && "number", (was !== undefined || isNew.has(column)) && "changed", spoken.has(at(index, column)) && "said"].filter(Boolean).join(" ");
    const shown = place ? h("span", { class: `cite${place.moved ? " moved" : ""}` }, text) : text;
    return h(column === 0 ? "th" : "td", { class: classes, scope: column === 0 ? "row" : null, tabindex: index === 0 && column === 0 || place ? "0" : "-1", "data-row": index, "data-column": column,
      title: place ? (place.moved ? "Its source moved" : "Show its source") : null },
      shown, files && column === 0 && [" ", h("button", { type: "button", class: "plain", "aria-label": `Open ${plain(text)}`, onclick: () => openFile(text, index) }, "Open")], place?.moved && h("span", { class: "unseen" }, " (its source moved)"), was !== undefined && h("span", { class: "cell-was" }, h("span", { class: "unseen" }, "Before: "), was || "empty"));
  }));
  const rowsBody = h("tbody");
  const pickCell = (cell) => {
    if (file) return;
    const [row, column] = [Number(cell.dataset.row), Number(cell.dataset.column)];
    pick(cellPlace(block, row, column), rows[row][column], cell);
  };
  const table = h("table", {
    "aria-label": block.heading, onclick: (event) => {
      const cell = !event.target.closest("button") && event.target.closest("[data-row]");
      if (cell && getSelection().isCollapsed) pickCell(cell);
    }, onkeydown: (event) => {
      const cell = event.target.closest("[data-row]");
      if (!cell) return;
      if (event.target.closest("button") && (event.key === "Enter" || event.key === " ")) return;
      if (event.key === "Enter" || event.key === " ") { event.preventDefault(); return pickCell(cell); }
      const step = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] }[event.key];
      if (!step || event.metaKey || event.ctrlKey || event.altKey) return;
      event.preventDefault();
      const [row, column] = [Number(cell.dataset.row) + step[0], Number(cell.dataset.column) + step[1]];
      reach(row);
      table.querySelector(`[data-row="${row}"][data-column="${column}"]`)?.focus();
    },
  }, h("thead", {}, h("tr", {}, columns.map((name, column) => h("th", { scope: "col", class: number[column] ? "number" : null }, name)))), rowsBody);
  const reach = grow(rowsBody, rows, make);
  if (block.gone_rows?.length) table.append(h("tbody", {}, block.gone_rows.slice(0, 200).map((row) => h("tr", { class: "is-gone" }, row.map((text) => h("td", {}, text))))));
  element.append(h("div", { class: "scroll" }, table));
  if (block.gone_rows?.length > 200) element.append(h("p", { class: "soft small" }, `${block.gone_rows.length - 200} more rows are gone.`));
  if (rows.length > 150) element.append(h("p", { class: "soft small" }, `${rows.length.toLocaleString("en-GB")} rows`));
  if (block.reordered) element.append(h("p", { class: "soft small" }, `The ${block.reordered} are in another order than before.`));
  if (block.gone_columns?.length) element.append(h("p", { class: "soft small cell-was" }, `Columns that are gone: ${block.gone_columns.join(", ")}`));
  return reach;
}

const cellPlace = (block, row, column) => ({
  cell: { row: block.rows[row][0], column: block.columns[column], ...(block.heading ? { heading: block.heading } : {}) },
});

// ---- Charts ----

function drawChart(element, block, file) {
  const table = (file ?? state.view.blocks).find((other) => other.n === block.table);
  const show = (index) => {
    if (file) return;
    const column = table.columns.indexOf(block.value);
    const cell = reveal({ block: block.table, row: index, column });
    pick(cellPlace(table, index, column), table.rows[index][column], cell);
  };
  const amounts = block.points.map((_, index) => table.rows[index][table.columns.indexOf(block.value)]);
  const values = block.points.map(([, value]) => value);
  const [low, high] = values.reduce(([low, high], value) => [Math.min(low, value), Math.max(high, value)], [0, 0]);
  const span = high - low || 1;
  const caption = h("figcaption", {}, `${block.value} by ${block.label}, from the table above`);
  if (!block.line) {
    const bars = h("div", { class: "bars" }, block.points.slice(0, 200).map(([label, value], index) => {
      const bar = h("span", { class: `bar${value < 0 ? " below" : ""}` });
      const amount = h("span", { class: "amount" }, amounts[index]);
      // Room is left at the end for the longest number.
      const share = (part) => `calc((100% - 6rem) * ${part / span})`;
      bar.style.left = share(Math.min(value, 0) - low);
      bar.style.width = share(Math.abs(value));
      amount.style.left = `calc(${share(Math.max(value, 0) - low)} + .45rem)`;
      return [h("span", { class: "label" }, label), h("button", { type: "button", onclick: () => show(index), "aria-label": `${plain(label)}: ${plain(amounts[index])}` }, bar, amount)];
    }));
    if (values.length > 200) caption.append(`. The first 200 of ${values.length} rows are drawn`);
    element.append(h("figure", {}, bars, caption));
    return;
  }
  const holder = h("div");
  element.append(h("figure", {}, holder, caption));
  const draw = (width) => {
    const [tall, left, foot] = [220, 8, 24];
    const x = (index) => left + (width - 2 * left) * (values.length > 1 ? index / (values.length - 1) : 0.5);
    const y = (value) => 18 + (tall - foot - 18) * (1 - (value - low) / span);
    const every = Math.ceil(values.length / Math.max(2, Math.floor(width / 90)));
    const top = values.indexOf(high);
    const marked = new Set([values.length - 1, top]);
    const anchor = (index) => index === 0 ? "start" : index === values.length - 1 ? "end" : "middle";
    holder.replaceChildren(svg("svg", { viewBox: `0 0 ${width} ${tall}`, role: "img", "aria-label": `${plain(block.value)} by ${plain(block.label)}. The table above has the same numbers.` },
      svg("line", { class: "grid", x1: left, x2: width - left, y1: y(0), y2: y(0) }),
      svg("polyline", { class: "line", points: values.map((value, index) => `${x(index)},${y(value)}`).join(" ") }),
      values.map((value, index) => [
        values.length <= 60 && svg("circle", { class: "dot", cx: x(index), cy: y(value), r: 5, onclick: () => show(index) }, svg("title", {}, `${block.points[index][0]}: ${amounts[index]}`)),
        marked.has(index) && svg("text", { x: x(index), y: y(value) - 9, "text-anchor": anchor(index) }, amounts[index]),
        index % every === 0 && svg("text", { x: x(index), y: tall - 6, "text-anchor": anchor(index) }, block.points[index][0].slice(0, 14)),
      ])));
  };
  new ResizeObserver(() => draw(Math.min(720, holder.clientWidth || 600))).observe(holder);
}

// ---- Pages and files ----

function drawFrame(sheet, view) {
  sheet.append(h("p", { class: "frame-note" }, "An agent made this page. It is shown without scripts, forms or network."));
  const frame = h("iframe", { class: "frame", sandbox: "", title: "The page an agent made", referrerpolicy: "no-referrer" });
  const again = () => { left.hidden = true; return load(); };
  const left = h("p", { class: "alert", role: "status", hidden: true }, "Links do not open in here. ",
    button("Show the page again", again, { class: "plain" }));
  sheet.append(left, frame);
  // A load we asked for is ours. Any other means a link was pressed: it was blocked, and that leaves the frame empty.
  let ours = false;
  frame.addEventListener("load", () => {
    if (!frame.src) return;
    if (!ours) left.hidden = false;
    ours = false;
  });
  const aim = (address) => { ours = true; frame.src = inside(address); };
  const load = () => drawn.frame = ask("/api/frame", { key: view.key, version: view.version, path: view.path })
    .then((answer) => { aim(answer.frame); return { frame, address: answer.frame, aim, again, empty: () => !left.hidden }; })
    .catch((error) => { frame.replaceWith(h("p", { class: "alert bad" }, sentence(error.message))); return null; });
  load();
  if (!view.source?.lines.length) return;
  add(sheet, [h("h2", { class: "block heading level-3" }, "What changed in its source"),
    view.source.lines.map((line) => drawBlock({ ...line, n: undefined }, [], [])),
    view.source.total > view.source.lines.length && h("p", { class: "soft small" }, `The first ${view.source.lines.length} of ${view.source.total} lines.`)]);
}

function drawFile(sheet, view) {
  const { file } = view;
  sheet.append(h("p", { class: "soft" }, h("bdi", {}, file.name), `, ${file.media}, ${file.size.toLocaleString("en-GB")} bytes`));
  if (file.show === "frame") drawFrame(sheet, view);
  if (file.show === "image") drawPicture(sheet, view, file.media);
  sheet.append(save(view, file.name));
}

function drawPicture(sheet, view, media) {
  const holder = h("p");
  const failed = (text) => holder.replaceChildren(h("span", { class: "alert bad" }, text));
  const image = h("img", { class: "picture", alt: view.title, onerror: () => failed(`This file says it is ${media}, but it cannot be shown as a picture.`) });
  holder.append(image);
  sheet.append(holder);
  content(view).then((blob) => { image.src = blob; }, (error) => failed(sentence(error.message)));
}

const contentOf = (view) => `/api/content?${new URLSearchParams({ key: view.key, version: view.version, ...(view.path ? { path: view.path } : {}) })}`;

async function content(view, more = "") {
  const url = URL.createObjectURL(await ask(contentOf(view) + more, null, true));
  urls.push(url);
  return url;
}

const save = (view, name, more = "") => h("p", {}, button("Download", async () => {
  try {
    h("a", { href: await content(view, more), download: plain(name).replace(/[/\\]/g, "_") }).click();
  } catch (error) {
    news(error.message);
  }
}));

// ---- Places ----

const same = (one, two) => JSON.stringify(one ?? null) === JSON.stringify(two ?? null);
/** Whether two places are the same spot. The heading and the text beside it only help to find it. */
const samePlace = (one, two) => one?.cell && two?.cell
  ? one.cell.row === two.cell.row && one.cell.column === two.cell.column && (one.cell.heading ?? two.cell.heading) === (two.cell.heading ?? one.cell.heading)
  : same(one, two);

function pick(at, shown, element) {
  document.querySelector(".picked")?.classList.remove("picked");
  element?.classList.add("picked");
  state.place = { at, shown, element };
  drawSide();
  // On a phone the card covers the lower half, so bring the place above it.
  const card = document.querySelector(".card.place");
  if (element && card && getComputedStyle(card).position === "fixed") {
    const hidden = element.getBoundingClientRect().bottom + 16 - card.getBoundingClientRect().top;
    if (hidden > 0) scrollBy({ top: hidden });
  }
  say(`${plain(shown).slice(0, 100)}. ${sourceOf(at) ? "Its source is shown beside the artifact." : "No source is given."}`);
}

function unpick(focus) {
  const element = state.place?.element;
  element?.classList.remove("picked");
  state.place = null;
  drawSide();
  if (focus) element?.focus();
}

/** A key may be a name that every object has, such as `constructor`. */
const sourceFor = (name) => Object.hasOwn(state.view.sources, name) ? state.view.sources[name] : undefined;
const cited = (at) => (state.view.cites ?? []).find((cite) => samePlace(cite.at, at));
const sourceOf = (at) => {
  const cite = cited(at);
  return cite && sourceFor(cite.key);
};

/** Scrolls to a spot, drawing what is before it first. */
function reveal(spot) {
  drawn.reach?.(state.view.blocks.findIndex((block) => block.n === spot.block));
  const known = drawn.blocks.get(spot.block);
  if (!known) return null;
  known.reach?.(spot.row);
  const cell = spot.row !== undefined && known.element.querySelector(`[data-row="${spot.row}"][data-column="${spot.column}"]`);
  const target = cell || known.element;
  target.scrollIntoView({ block: "center" });
  return target;
}

/** Where an element of the artifact is, so that it can be found again when the page is drawn anew. */
function spotOf(element) {
  const [block] = [...drawn.blocks].find(([, known]) => element && known.element.contains(element)) ?? [];
  if (block === undefined) return null;
  const { row, column } = element.dataset;
  return row === undefined ? { block } : { block, row: Number(row), column: Number(column) };
}

async function show(item) {
  if (item.spot?.element) {
    let page = await drawn.frame;
    if (page?.empty()) page = await page.again();
    if (page) {
      page.aim(`${page.address}#${item.at.element}`);
      page.frame.scrollIntoView({ block: "center" });
    }
    return pick(item.at, item.at.element, null);
  }
  if (!item.spot) return;
  const element = reveal(item.spot);
  pick(item.at, item.at.cell ? element.firstChild.textContent : item.at.passage.quote, element);
  element.focus({ preventScroll: true });
}

function nextChange(back) {
  const changed = state.view.blocks?.map((block, index) => ({ block, index })).filter(({ block }) => block.change && block.change !== "gone") ?? [];
  if (!changed.length) return;
  state.change = ((state.change ?? (back ? 0 : -1)) + (back ? -1 : 1) + changed.length) % changed.length;
  const { block } = changed[state.change];
  const first = block.cells?.[0];
  reveal(first ? { block: block.n, row: first[0], column: first[1] } : { block: block.n })?.focus({ preventScroll: true });
}

/** A passage with a little of the text on each side, so that it can be told from equal words elsewhere. */
function passage(text, start, end) {
  const low = (at) => at > 0 && at < text.length && (text.charCodeAt(at) & 0xfc00) === 0xdc00;
  const whole = (at) => (low(at) ? at - 1 : at);
  [start, end] = [whole(start), whole(end)];
  const [from, to] = [whole(Math.max(0, start - 32)), whole(Math.min(text.length, end + 32))];
  return { passage: { quote: text.slice(start, end), before: text.slice(from, start), after: text.slice(end, to) } };
}

/** Offers a comment on the words a person selected. */
function selected() {
  $("pick")?.remove();
  const selection = getSelection();
  if (!host.decides || selection.isCollapsed || !selection.rangeCount || !drawn.blocks.size) return;
  const range = selection.getRangeAt(0);
  const known = [...drawn.blocks.values()].find((known) => known.text?.contains(range.startContainer));
  if (!known) return;
  const before = document.createRange();
  before.selectNodeContents(known.text);
  before.setEnd(range.startContainer, range.startOffset);
  const start = visibleLength(before);
  const inside = known.text.contains(range.endContainer) ? visibleLength(range) : known.block.text.length - start;
  const end = Math.min(known.block.text.length, start + inside);
  if (!known.block.text.slice(start, end).trim()) return;
  const box = range.getBoundingClientRect();
  const offer = button("Comment on this", () => {
    offer.remove();
    const at = passage(known.block.text, start, end);
    getSelection().removeAllRanges();
    pick(at, at.passage.quote, known.element);
    focusWords();
  }, { id: "pick" });
  offer.addEventListener("pointerdown", (event) => event.preventDefault());
  offer.style.left = `${Math.max(8, box.left + scrollX)}px`;
  offer.style.top = `${box.bottom + scrollY + 6}px`;
  document.body.append(offer);
}

/** The length of a range without the words that only a screen reader hears. */
function visibleLength(range) {
  const copy = range.cloneContents();
  copy.querySelectorAll(".unseen").forEach((hidden) => hidden.remove());
  return copy.textContent.length;
}

const side = (name) => document.querySelector(`aside [aria-label="${name}"]`);
const focusWords = () => document.querySelector(".place textarea, .decide textarea")?.focus();

// ---- The side: the decision, the place, the comments, the sources, the versions ----

function drawSide() {
  const { view, place } = state;
  const side = document.querySelector("aside");
  if (!side || !view?.key) return;
  side.replaceChildren(...(host.side(view, place) ?? [place && placeCard(view, place), decisionCard(view), ...host.cards(view), commentsCard(view), sourcesCard(view), versionsCard(view), help()]).filter(Boolean));
  hideDock();
}

const help = () => h("p", { class: "keys" }, h("kbd", {}, "Tab"), " next number, ", h("kbd", {}, "j"), " ", h("kbd", {}, "k"), " next or last paragraph, ",
  h("kbd", {}, "Enter"), " open, ", host.decides && [h("kbd", {}, "c"), " comment, "], h("kbd", {}, "n"), " next change, ", h("kbd", {}, "Esc"), " close");

function words(label, id) {
  const slot = `${state.view.key} ${id}`;
  const box = h("textarea", { "aria-label": label, placeholder: label, maxlength: 10000, oninput: () => drafts.set(slot, box.value) });
  box.value = drafts.get(slot) ?? "";
  return { box, sent: () => drafts.delete(slot) };
}

async function decide(act_, box, at) {
  const { view } = state;
  const body = { key: view.key, version: view.version, shown: view.shown, act: act_, words: box?.box.value ?? "", at };
  if (!await act("/api/decide", body, act_ === "approve" ? `Version ${view.version} is approved.` : `Version ${view.version} is refused.`)) return;
  box?.sent();
  Object.assign(state, { refusing: false, place: null });
  await open(false, () => side("Decision"));
}

const standingName = (standing) => ({ waiting: host.decides ? "Waiting for your decision" : "Waiting for a person's decision", approved: "Approved", accepted: "Accepted under a mandate, and approved by nobody", refused: "Refused" })[standing];

function warnings(view) {
  return [
    view.gone && h("p", { class: "alert bad" }, "This is no longer in the store. You are reading its last version."),
    cannotRead(view, view.unchecked ? "So nobody can say where this artifact stands." : "It may be a comment on this artifact."),
    view.moved.length > 0 && !view.unchecked && h("p", { class: "alert" }, "It no longer holds. ", many(view.moved.length, "source"), view.moved.length === 1 ? " moved or is gone: " : " moved or are gone: ", list(view.moved.map((name) => go(name)))),
    view.weak.length > 0 && h("p", { class: "alert" }, "It rests on a fact that is wrong or disputed: ", list(view.weak.map((name) => go(name)))),
    view.ignored > 0 && host.proved && h("p", { class: "alert bad" }, `${many(view.ignored, "decision was", "decisions were")} not made by a person, or not for what is stored now, and ${view.ignored === 1 ? "does" : "do"} not count.`),
    view.ignored > 0 && !host.proved && h("p", { class: "alert bad" }, `${many(view.ignored, "decision has", "decisions have")} no seal of yours for what is stored now, and ${view.ignored === 1 ? "does" : "do"} not count. Someone else wrote ${view.ignored === 1 ? "it" : "them"}, or changed this version or a source after you decided.`),
    view.problems?.slice(0, 5).map((problem) => h("p", { class: "alert" }, sentence(problem))),
    view.cites_hidden > 0 && h("p", { class: "alert" }, `${many(view.cites_hidden, "more place")} with a source ${view.cites_hidden === 1 ? "is" : "are"} not shown.`),
    view.problems?.length > 5 && h("p", { class: "alert" }, `${view.problems.length - 5} more citations are broken.`),
  ].flat().filter(Boolean);
}

/** What a writer said about itself. It proves nothing, so it is never drawn like a decision. */
const claims = (wrote) => list(wrote.map(([what, name]) => h("span", {}, `${what} `, h("bdi", {}, start(name, 60)))));

const says = () => host.proved ? "By " : "Says it is by ";
const list = (items) => items.flatMap((item, index) => (index ? [", ", item] : [item]));

/** What a mandate said about this version. A source can bring the words, so they are only text. */
function ruled({ ruling }) {
  if (!ruling) return null;
  const { mandate, given_by: by, stopped, checks = [], also = [] } = ruling;
  return h("div", { class: "soft small" },
    h("p", {}, stopped ? "It is covered by " : "Accepted under ", go(mandate.key, mandate.version), `, version ${mandate.version}, given by ${host.who(by)}`, stopped ? ", and waits all the same: " : ".", stopped && h("bdi", {}, stopped.why)),
    checks.length > 0 && h("ul", { class: "list" }, checks.map((one) => h("li", {}, `${one.check}: ${one.says.replace("_", " ")}, `, h("bdi", {}, one.why)))),
    also.map((one) => h("p", {}, "Left to a person by ", go(one.mandate.key, one.mandate.version), " too: ", h("bdi", {}, one.stopped.why))));
}

function decisionCard(view) {
  const old = view.version !== view.latest;
  const { decision, standing } = view;
  const card = h("section", { class: "card decide", "aria-label": "Decision", tabindex: "-1" });
  const about = decision && decision.version === view.version
    ? h("p", { class: "soft small" }, `By ${decision.by}, `, when(decision.recorded_at))
    : decision && h("p", { class: "soft small" }, `Version ${decision.version} was ${decision.act === "approve" ? "approved" : "refused"}, `, when(decision.recorded_at));
  add(card, [view.unchecked && !old ? h("p", { class: "state moved" }, "Cannot be checked") : h("p", { class: `state ${view.moved.length && standing === "approved" ? "moved" : standing}` }, old ? `Version ${view.version} of ${view.latest}` : view.moved.length && standing === "approved" ? "Approved, but it no longer holds" : standingName(standing)), about]);
  const alerts = warnings(view);
  if (alerts.length) card.append(h("div", { class: "alerts" }, alerts));
  add(card, [view.lets_through && !old && h("p", { class: "alert" }, h("strong", {}, "A yes to it means: "), h("bdi", {}, view.lets_through)), ruled(view), howMade(view)]);
  if (old || view.unreadable || view.gone || !host.decides) return card;
  const own = host.yes(view);
  if (own?.closed) {
    card.append(own.part);
    return card;
  }
  if (state.refusing) {
    const said = words("What is wrong?", "refusal");
    add(card, [said.box, h("div", { class: "row" }, button(`Refuse version ${view.version}`, () => decide("refuse", said), { class: "button main" }), button("Cancel", () => { state.refusing = false; drawSide(); }))]);
    return card;
  }
  if (own) card.append(own.part);
  card.append(h("div", { class: "row" },
    standing !== "approved" && button(`Approve version ${view.version}`, () => own ? own.approve() : decide("approve"), { class: "button main", disabled: view.unchecked || view.moved.length > 0 }),
    standing !== "refused" && button("Refuse", refuse)));
  if (view.unchecked) card.append(h("p", { class: "soft small" }, "It can be approved when everything under it can be read."));
  else if (view.moved.length && standing !== "approved") card.append(h("p", { class: "soft small" }, "It can be approved again when an agent has brought it up to date."));
  return card;
}

/** How a version was made, as its writer says. The text does not show that, so it stands beside the yes. All of it is
    text, whatever it holds. `named` draws the script or the playbook. */
function howMade({ made }, named = (name, version) => go(name, version)) {
  if (!made) return null;
  const { how, words: said, at, commit, file, by } = made;
  const code = () => h("code", { class: "words" }, h("bdi", {}, said));
  const which = by && [named(by.key, by.version), `, version ${by.version}`];
  const told = {
    formula: () => ["It was worked out: ", code()],
    query: () => ["It answers a query", at ? [" that ran ", when(at)] : commit ? ` that saw this space up to its change ${commit}` : null, ": ", code()],
    script: () => ["It was made by the script ", which ?? h("bdi", {}, file)],
    step: () => ["It was made in the step “", h("bdi", {}, said), "” of the playbook ", which],
  }[how];
  return told && h("div", { class: "how-made small" }, h("p", {}, told()), by?.newer && h("p", { class: "alert" }, `There is a newer version of this ${how === "step" ? "playbook" : "script"}. The text still says what the older one made.`));
}

function refuse() {
  state.refusing = true;
  state.place = null;
  drawSide();
  const box = document.querySelector(".decide textarea");
  box?.scrollIntoView({ block: "center" });
  box?.focus();
}

let docked;

/** The same buttons twice on one screen would only make the reader wonder. */
function hideDock() {
  docked?.disconnect();
  const foot = document.querySelector(".dock");
  const card = document.querySelector(".card.decide");
  if (!foot || !card) return;
  docked = new IntersectionObserver((seen) => { foot.hidden = seen.at(-1).isIntersecting; });
  docked.observe(card);
}

/** On a phone the decision stays in reach at the foot of the page. */
function dock(view) {
  if (view.version !== view.latest || view.unreadable || view.gone || !host.decides) return "";
  // What has to be chosen stands beside the buttons in the card, so these would only be in the way.
  if (host.yes(view)) return "";
  const stale = view.unchecked || view.moved.length > 0;
  return h("div", { class: "dock" }, h("span", { class: `state ${stale ? "moved" : view.standing}` }, view.unchecked ? "Cannot be checked" : stale ? "No longer holds" : { waiting: "Waiting", approved: "Approved", accepted: "Accepted", refused: "Refused" }[view.standing]),
    h("div", { class: "row" }, view.standing !== "refused" && button("Refuse", refuse),
      view.standing !== "approved" && button(`Approve version ${view.version}`, () => decide("approve"), { class: "button main", disabled: stale })));
}

function label(at) {
  if (!at) return "The whole artifact";
  if (at.cell) return `${at.cell.row}, ${at.cell.column}`;
  return at.element ? `Element ${at.element}` : "These words";
}

function placeCard(view, place) {
  const source = sourceOf(place.at);
  const said = words("Comment", JSON.stringify(place.at ?? null));
  const latest = view.version === view.latest;
  const send = async () => {
    if (!await act("/api/comment", { key: view.key, version: view.version, shown: view.shown, at: place.at, words: said.box.value }, "Your comment is saved.")) return;
    said.sent();
    const spot = spotOf(place.element);
    state.place = null;
    await open(false, () => (spot && reveal(spot)) ?? side("Comments"));
  };
  return h("section", { class: "card place", "aria-label": "The place you chose" },
    h("div", { class: "head" }, h("p", { class: "soft small" }, label(place.at)), h("button", { type: "button", class: "plain", onclick: () => unpick(true) }, "Close")),
    place.shown && h("p", { class: "shown" }, h("bdi", {}, place.shown)),
    source ? sourceDetails(source) : place.at && h("p", { class: "soft small" }, cited(place.at) ? "Its source is not among the first 1,000, so it is not shown here. Read “Everything that is stored”." : "The agent gave no source for this place."),
    host.decides && said.box, host.decides && h("div", { class: "row" }, button("Comment", send, { class: "button main" }), latest && view.standing !== "refused" && button("Refuse with this comment", () => decide("refuse", said, place.at))));
}

function sourceDetails(source) {
  const row = (name, ...value) => [h("dt", {}, name), h("dd", {}, value)];
  if (source.problem) return h("p", { class: "alert bad" }, "Its source cannot be read: ", key(source.key), ": ", h("bdi", {}, source.problem));
  if (source.missing) return h("p", { class: "alert bad" }, "Its source is missing: ", key(source.key), ` version ${source.version}.`);
  const newer = source.latest !== source.version;
  return [
    source.gone && h("p", { class: "alert bad" }, "The source is no longer in the store. This is what it said when it was used."),
    source.moved && !source.gone && h("p", { class: "alert" }, newer ? [`The source moved to version ${source.latest}, `, when(source.latest_recorded_at), ". It is now ", h("strong", {}, h("bdi", {}, start(source.latest_value, 200))), "."] : "Something under this source moved, so it may be wrong."),
    ["wrong", "superseded", "disputed"].includes(source.status) && h("p", { class: "alert bad" }, `The source is marked ${source.status}.`),
    h("dl", {}, row("Source", go(source.key, newer ? source.version : null)), row("Value", h("bdi", {}, start(source.value, 400))),
      row("Version", `${source.version}${source.moved ? "" : ", which still holds"}`), row("Recorded", when(source.recorded_at)), source.wrote.length > 0 && row(host.proved ? "By" : "Says it is by", claims(source.wrote)),
      row("Status", source.terms.status), row("Where it comes from", KNOWN[source.terms.kind] ?? source.terms.kind), source.terms.valid && row("True", during(source.terms.valid)),
      source.terms.public_at && row("Public", dated(source.terms.public_at)), source.terms.due && row("Look again", "by ", dated(source.terms.due)),
      source.rests_on?.length > 0 && row("Rests on", list(source.rests_on.slice(0, 8).map((under) => go(under.key, under.version))), source.rests_on.length > 8 && ` and ${source.rests_on.length - 8} more`)),
    source.evidence?.length > 0 && evidence(source.evidence),
    source.text && h("p", { class: "words small" }, start(source.text, 600)),
  ];
}

const evidence = (items, most = 5) => h("div", {}, items.slice(0, most).map((item) => h("p", { class: "quoted" }, item.quote && [h("bdi", {}, `“${item.quote}”`), h("br")], h("bdi", { class: "small" }, item.source))), items.length > most && h("p", { class: "soft small" }, `and ${items.length - most} more: open the source to see them`));

function commentsCard(view) {
  const open_ = view.comments.filter((comment) => comment.open);
  const done = view.comments.filter((comment) => !comment.open);
  const card = h("section", { class: "card", "aria-label": "Comments", tabindex: "-1" }, h("h2", {}, open_.length ? many(open_.length, "open comment") : "Comments"));
  if (open_.length) card.append(h("ul", { class: "list" }, open_.map((comment) => commentRow(comment, view))));
  else card.append(h("p", { class: "soft small" }, host.decides ? "None open. Press a number or a cell, or select words, to comment on them." : "None open."));
  if (view.comments_hidden) card.append(h("p", { class: "alert" }, `${many(view.comments_hidden, "older comment")} that ${host.proved ? "no person wrote" : "you did not write"} ${view.comments_hidden === 1 ? "is" : "are"} not shown.`));
  if (done.length) card.append(h("details", {}, h("summary", { class: "soft small" }, `${done.length} settled`), h("ul", { class: "list" }, done.map((comment) => commentRow(comment, view)))));
  if (host.decides) card.append(h("p", { class: "row" }, h("button", { type: "button", class: "plain", onclick: commentOnWhole }, "Comment on the whole artifact")));
  return card;
}

function commentOnWhole() {
  pick(null, "", null);
  focusWords();
}

function commentRow(comment, view) {
  const { at, then, now } = comment;
  const where = at && (comment.spot ? h("button", { type: "button", class: "plain", onclick: () => show(comment) }, label(at)) : label(at));
  const changed = at?.cell && now !== null && then !== null && now !== then;
  return h("li", { class: comment.open ? null : "done" },
    h("p", { class: "top" }, h("span", {}, !comment.yours && h("strong", { class: "warn" }, "Not confirmed: "), h("bdi", {}, start(comment.by, 60))), h("span", {}, `version ${comment.version}, `, when(comment.recorded_at))),
    !comment.yours && comment.wrote.length > 0 && h("p", { class: "soft small" }, says(), claims(comment.wrote)),
    at && h("p", { class: "small" }, where, changed && [": then ", h("bdi", {}, start(then, 200)), ", now ", h("strong", {}, h("bdi", {}, start(now, 200)))]),
    at && !at.cell && then && h("p", { class: "quoted" }, h("bdi", {}, start(then, 300))),
    comment.lost && h("p", { class: "small soft" }, "This place is no longer in the artifact. ", comment.version !== view.version && go(view.key, comment.version, `Open version ${comment.version}`)),
    h("p", { class: "words" }, comment.words),
    comment.open && host.decides && h("p", { class: "row" }, h("button", { type: "button", class: "plain small", onclick: async () => {
      if (await act("/api/settle", { key: comment.key }, "The comment is settled.")) open(false, () => side("Comments"));
    } }, "Settle")));
}

function sourcesCard(view) {
  const sources = Object.values(view.sources);
  if (!sources.length) return h("section", { class: "card" }, h("h2", {}, "Sources"), h("p", { class: "soft small" }, view.evidence?.length ? "It rests on its evidence, not on other facts." : "It rests on no facts."));
  const row = (source) => {
    const cite = view.cites?.find((cite) => cite.key === source.key && cite.spot);
    return h("li", {}, h("p", { class: "top" }, cite ? h("button", { type: "button", class: "plain", onclick: () => show(cite) }, key(source.key)) : go(source.key, source.moved && !source.missing ? source.version : null),
      source.missing ? h("span", { class: "state moved" }, source.problem ? "cannot be read" : "missing") : h("bdi", {}, start(source.value, 60))),
      source.moved && !source.missing && h("p", { class: "state moved" }, source.gone ? "No longer in the store" : source.latest === source.version ? "Something under it moved" : `Moved to version ${source.latest}`));
  };
  return h("section", { class: "card", "aria-label": "Sources" }, h("h2", {}, many(view.sources_total, "source")), h("ul", { class: "list compact" }, sources.slice(0, 100).map(row)), view.sources_total > 100 && h("p", { class: "soft small" }, "The first 100 are shown."));
}

function versionsCard(view) {
  const row = (version) => {
    const here = version.version === view.version;
    const name = `Version ${version.version}`;
    const wrote = version.wrote.length > 0 && h("p", { class: "soft small" }, says(), claims(version.wrote));
    return h("li", {}, h("p", { class: "top" }, here ? h("strong", {}, name) : go(view.key, version.version === view.latest ? null : version.version, name), when(version.recorded_at)),
      wrote, version.version < view.version && h("a", { class: "small", href: `/w/${view.key}?${new URLSearchParams({ ...(view.version === view.latest ? {} : { v: view.version }), since: version.version, side: 1 })}`, onclick: follow, "aria-label": `Compare version ${version.version} with version ${view.version}` }, "Compare"), version.act && h("p", { class: `state ${version.act === "approve" ? "approved" : "refused"}` }, `${version.act === "approve" ? "Approved" : "Refused"}${host.proved ? ` by ${version.act_by}` : ""}`));
  };
  const claimed = !host.proved && view.versions.some((version) => version.wrote.length) && h("p", { class: "soft small" }, "Each writer says for itself who it is. Such a name approves nothing.");
  return h("section", { class: "card", "aria-label": "Versions" }, h("h2", {}, many(view.versions.length, "version")), h("ol", { class: "list" }, view.versions.slice(0, 50).map(row)), claimed, view.versions.length > 50 && h("p", { class: "soft small" }, "The newest 50 are shown."));
}

// ---- Keys ----

function onKey(event) {
  if (event.key === "Escape") {
    if ($("pick")) return $("pick").remove();
    if (state.refusing) { state.refusing = false; return drawSide(); }
    if (state.place) return unpick(true);
  }
  if (event.target.matches("input, textarea, select") || event.metaKey || event.ctrlKey || event.altKey || !state.view?.key) return;
  const here = document.activeElement?.closest?.(".block");
  if (event.key === "j" || event.key === "k") {
    const step = event.key === "j" ? 1 : -1;
    const blocks = state.view.blocks?.filter((block) => block.change !== "gone" && block.shape !== "rule") ?? [];
    const at = blocks.findIndex((block) => drawn.blocks.get(block.n)?.element === here);
    const block = blocks[Math.min(blocks.length - 1, Math.max(0, at < 0 ? 0 : at + step))];
    if (block) reveal({ block: block.n })?.focus({ preventScroll: true });
  } else if (event.key === "Enter" && document.activeElement === here && here) {
    const known = [...drawn.blocks.values()].find((known) => known.element === here);
    if (known?.text) pick(passage(known.block.text, 0, known.block.text.length), known.block.text, here);
  } else if (event.key === "c" && host.decides) {
    event.preventDefault();
    if (state.place) focusWords();
    else commentOnWhole();
  } else if (event.key === "n" || event.key === "N") {
    nextChange(event.key === "N");
  }
}

document.addEventListener("keydown", onKey);
document.addEventListener("pointerup", () => setTimeout(selected));
document.addEventListener("keyup", (event) => { if (event.shiftKey || event.key === "Shift") selected(); });
addEventListener("popstate", () => open(true));
addEventListener("hashchange", () => enter().then(() => open(true)));
// By then every script of the page has run.
addEventListener("DOMContentLoaded", () => host.start());
