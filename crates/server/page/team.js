// The pages for a team: board, tasks, agents and activity. It uses the functions of `app.js`, which runs first, and
// keeps its rule: whatever an agent wrote only ever becomes text.
"use strict";

const meta = (name) => document.querySelector(`meta[name="${name}"]`).content;
const me = { workspace: meta("workspace"), name: meta("person"), role: meta("role") };
const decides = me.role === "approve" || me.role === "manage";
const manages = me.role === "manage";
/** The addresses that the new app draws. A link to one of them loads the page anew. */
const ANSWERS = meta("answers").split(" ");
/** One that ends with a slash is all below it. */
const isAnswered = (path) => ANSWERS.some((one) => one.endsWith("/") ? path.startsWith(one) : path === one);

const STAGES = { ready: "Ready", blocked: "Blocked", claimed: "In work", waiting: "Waits for a person", done: "Done", dropped: "Dropped" };
const LOOKS = { ready: "waiting", blocked: "quiet", claimed: "working", waiting: "moved", done: "approved", dropped: "refused" };
const TASKS = "sys/tasks/";
const PART = 50;
/** More rows than this are not asked for again at each change. The page offers it instead. */
const MOST_FRESH = 600;

const stage = (name, words) => h("span", { class: `state ${LOOKS[name] ?? "quiet"}` }, words ?? STAGES[name] ?? name);
const taskAddress = (name) => `/t/${name.slice(TASKS.length)}`;
const isTask = (name) => name.startsWith(TASKS);
const link = (href, ...children) => h("a", { href, onclick: follow }, children);
const taskLink = (name, title) => link(taskAddress(name), withCode(title || name));
const exact = ({ key: name, version }) => link(address(name, version), key(name), version ? ` version ${version}` : "");
const post = (path, body, signal) => ask(path, body ?? {}, false, "", signal);
const field = (name, control, hint) => h("label", { class: "field" }, h("span", {}, name), control, hint && h("span", { class: "soft small" }, hint));

// ---- Names for people ----

/** What people call someone or something that has a name for programs. Two names that differ never look the same: the
    names have no capitals and no spaces, so both can be put in, and whatever would become unclear stays as it is. */
const called = (() => {
  /** The titles that parts of a page ask for in one moment, in one question. Without an answer the keys stay. */
  let asked = null;
  const titleOf = (name) => {
    if (!asked) {
      const names = new Set();
      const got = new Promise((done) => setTimeout(() => {
        asked = null;
        done(post("/api/names", { keys: [...names].slice(0, 100) }).then((answer) => answer.names, () => ({})));
      }));
      asked = { names, got };
    }
    asked.names.add(name);
    return asked.got.then((names) => Object.hasOwn(names, name) ? names[name] : null);
  };
  const AGENTS = "agents/", PERSONS = "people/";
  const large = (words) => words.slice(0, 1).toUpperCase() + words.slice(1);
  /** One part of a name: `how-we-work` is "How we work", and a day such as `2026-02-06` stays one. */
  const part = (name) => large(/--|-$/.test(name) ? name : name.replace(/(?<!\d)-|-(?!\d)/g, " "));
  const isAgent = (name) => String(name).startsWith(AGENTS);
  const short = (name) => {
    if (isAgent(name)) return name.slice(AGENTS.length);
    // We say "you" to the reader, so nobody else is called so.
    if (!name.startsWith(PERSONS) || name === `${PERSONS}you`) return name;
    return name.slice(PERSONS.length).split("/").map(part).join(" / ");
  };
  const word = (name, you) => !name ? "someone" : you && name === me.name ? "you" : short(name);
  const inside_ = (name, you) => [h("bdi", {}, word(name, you)), isAgent(name) && [icon("agent"), h("span", { class: "unseen" }, " (agent)")]];
  return {
    /** Someone where only text can stand, such as a choice or a sentence for a screen reader. */
    words: (name, you = true) => word(name, you) + (isAgent(name) ? " (agent)" : ""),
    /** Someone inside of a link. The page behind the link tells the name for programs. */
    inLink: (name, you = true) => h("span", { class: "who", title: name }, inside_(name, you)),
    /** Someone anywhere else. A press shows the name for programs, and another one hides it. */
    who(name, you = true) {
      if (!name) return h("span", {}, "someone");
      const it = h("button", { type: "button", class: "who", title: name, onclick: () => {
        const shows = it.classList.toggle("exact");
        it.replaceChildren(...[shows ? key(name) : inside_(name, you)].flat(2).filter(Boolean));
      } }, inside_(name, you));
      return it;
    },
    /** A thing that is known by its key: with its title, or as a person or an agent is called. A thing without a title
        stays as it is written. With an address it is a link, and the page behind it tells the key. Else a press does. */
    thing(name, href) {
      if (isAgent(name) || name.startsWith(PERSONS)) return called.who(name);
      const words = h("bdi", { class: "key" }, name);
      const it = href ? h("a", { href, title: name, onclick: follow }, words) : h("span", {}, words);
      titleOf(name).then((title) => {
        if (!title) return;
        if (href) return it.replaceChildren(h("bdi", {}, title));
        const press = h("button", { type: "button", class: "who", title: name, onclick: () => press.replaceChildren(press.classList.toggle("exact") ? key(name) : h("bdi", {}, title)) }, h("bdi", {}, title));
        it.replaceChildren(press);
      });
      return it;
    },
    /** A whole place in words, such as "Trials / 2026 / Week 48". */
    path: (name) => h("bdi", { title: name }, name.split("/").map(part).join(" / ")),
    /** A place without a page: as its folder is called outside, or else in the words of its name. */
    place(name, written) {
      if (!written) return part(name.slice(name.lastIndexOf("/") + 1));
      const [first] = written.split(/\s/);
      return first === first.toLowerCase() ? large(written) : written;
    },
    /** What the properties of one page or one table are called: `stock_g` is "Stock g". Where two would look the same,
        both stay as they are written. `within` is for the middle of a sentence. */
    fields(names) {
      const spaced = (name) => name.replace(/(?<=[\p{L}\p{N}])[_-](?=[\p{L}\p{N}])/gu, (sign, at) => /\d/.test(name[at - 1]) && /\d/.test(name[at + 1]) ? sign : " ");
      const isAlike = called.alike(names.map(spaced));
      const within = (name) => isAlike(spaced(name)) ? name : spaced(name);
      const words = (name) => isAlike(spaced(name)) || name !== name.toLowerCase() ? within(name) : large(spaced(name));
      const draw = (name) => {
        if (spaced(name) === name || isAlike(spaced(name))) return h("bdi", { title: name }, words(name));
        const it = h("button", { type: "button", class: "who", title: name, onclick: () => it.replaceChildren(it.classList.toggle("exact") ? key(name) : h("bdi", {}, words(name))) }, h("bdi", {}, words(name)));
        return it;
      };
      return { words, within, draw };
    },
    /** Which of these names look the same, so that each of them has to say more. */
    alike(names) {
      const looks = (name) => plain(name).normalize("NFKC").replace(/\s+/g, " ").trim().toLowerCase();
      const groups = Map.groupBy(names, looks);
      return (name) => groups.get(looks(name))?.length > 1;
    },
  };
})();

/** A short word that many pages have, such as `for sale`, has a quiet color. The same word always has the same one, and
    the word itself always stands there. */
const MOST_TONED = 24;
function toned(word) {
  if ([...word].length > MOST_TONED || /^\s*$|\n|\[\[/.test(word)) return h("bdi", {}, word);
  return h("bdi", { class: `tone tone-${TONES[steady(word, TONES.length)]}` }, word);
}

/** What stands between two backticks is drawn as code. */
const CODE = /(?<!`)`(?!`)([^`\n]+)`(?!`)/;
const withCode = (text) => h("bdi", {}, text.split(CODE).map((part, at) => at % 2 ? h("code", {}, part) : part));
/** The same where only text can stand, such as the name of the window. */
const withoutTicks = (text) => text.split(CODE).join("");

// ---- Times ----

const [MINUTE, HOUR, DAY] = [60000, 3600000, 86400000];
const hours = new Intl.DateTimeFormat("en-GB", { timeStyle: "short" });
const dayOfYear = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short" });
const dayOfAny = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric" });

/** When something was done, as people say it. The whole time is there on hover and for a screen reader. A history and
    an approval show the whole time, with `when`. */
function ago(text) {
  const whole = when(text);
  const [at, now] = [Date.parse(text), Date.now()];
  const passed = now - at;
  // Two clocks never agree quite. What is further ahead is no past.
  if (!(passed > -2 * MINUTE)) return whole;
  const before = new Date(now);
  before.setDate(before.getDate() - 1);
  const words = passed < MINUTE ? "just now" : passed < HOUR ? `${Math.floor(passed / MINUTE)} min ago` : passed < DAY ? `${Math.floor(passed / HOUR)} h ago`
    : new Date(at).toDateString() === before.toDateString() ? `yesterday, ${hours.format(at)}`
    : (new Date(at).getFullYear() === new Date(now).getFullYear() ? dayOfYear : dayOfAny).format(at);
  return h("time", { datetime: text, title: whole.textContent }, h("span", { "aria-hidden": "true" }, words), h("span", { class: "unseen" }, whole.textContent));
}

// ---- What this page does in its own way ----

Object.assign(host, {
  headers: () => ({}),
  away: "The server does not answer.",
  decides,
  proved: true,
  // People of one team sit in many places, so each reads the clock of their own computer.
  offset: (date) => -date.getTimezoneOffset(),
  who: called.words,
  bar,
  above: () => face(PLACE_LOOKS.artifacts),
  isElsewhere: (to) => isAnswered(new URL(to, location.origin).pathname.slice(SPACE.length)),
  // Without it the artifact can still be read, so a failure here is no failure of the page.
  also: (name) => ask(`/api/made?${new URLSearchParams({ key: name })}`).catch(() => null),
  cards: (view) => [doubtCard(view), madeCard(view)],
  origin: fromTask,
  shows: (item) => item.source === maker(state.view)?.task,
  signedOut,
  place,
  start: async () => {
    // The place to watch from is taken before the page is read, so that nothing falls between the two.
    live.at = await head().catch(() => null);
    await open(true);
    watch();
  },
});

/** Where each place lies that is no page of the space. */
const WAYS = {
  "/": ["Board"], "/today": ["Today"], "/journal": ["Journal"], "/people": ["People and agents"], "/start": ["Start"], "/artifacts": ["Artifacts"], "/agents": ["Agents"],
  "/tips": ["Tips"], "/plugins": ["Plugins"], "/activity": ["Activity"], "/trash": ["Trash"], "/new": [["/", "Board"], "New task"],
};

/** The way to what is open, each part with its address, and last its own name. */
function wayTo(path, name) {
  if (Object.hasOwn(WAYS, path)) return WAYS[path];
  if (path.startsWith("/t/")) return [["/", "Board"], name];
  if (/^\/(w\/)?agents\/[^/]+$/.test(path)) return [["/people", "People and agents"], name];
  if (path.startsWith("/w/sys/drafts/")) return [["/today", "Today"], name];
  if (path.startsWith("/w/") && !path.startsWith("/w/sys/")) return [["/artifacts", "Artifacts"], name];
  return [name];
}

/** The one line above every page: the list of pages, where the reader is, and what they can do with it. A page says
    what more there is: `way` to it, its `past`, and what is in `more`. */
function bar(name, { way = wayTo(pathHere(), name), past, more } = {}) {
  const here = pathHere();
  spacePages.showSide(here);
  const steps = way.filter(Boolean);
  // A name can be long. The whole one stands in the title of the page.
  const words = (step) => h("bdi", {}, start(plain(step), 40));
  const thing = /^\/(?:w|pages)\/(.+)|^\/(agents\/[^/]+)$/.exec(here);
  const name_ = thing?.[1] ?? thing?.[2];
  return [
    h("button", { type: "button", id: "all-pages", class: "ib", "aria-label": "Menu", title: "Show or hide the list of pages", "aria-controls": "side", "aria-expanded": String(spacePages.isSideOpen()), onclick: () => spacePages.toggleSide() }, icon("side")),
    h("nav", { class: "crumbs", "aria-label": "Where you are" }, steps.map((step, at) => [at > 0 && h("span", { "aria-hidden": "true" }, "/"),
      Array.isArray(step) ? h("a", { href: step[0], title: plain(step[1]), onclick: follow }, words(step[1])) : h("span", { "aria-current": "page" }, words(step))])),
    h("span", { class: "room" }),
    name_ && !name_.startsWith("sys/") && spacePages.star(name_), past,
    more ?? (name_ ? moreOf(nameForPrograms(name_)) : here.startsWith("/t/") && moreOf(nameForPrograms(TASKS + here.slice(3)))),
  ];
}

/** What a person seldom needs stands behind three dots. */
const moreOf = (...children) => h("details", { class: "more-of", onkeydown: closeWithEscape }, h("summary", { class: "ib", "aria-label": "More" }, icon("dots")), h("div", { class: "menu" }, children));
const nameForPrograms = (name) => h("p", { class: "small" }, "Its name for programs is ", key(name), ".");

function closeWithEscape(event) {
  if (event.key !== "Escape" || !event.currentTarget.open) return;
  event.stopPropagation();
  event.currentTarget.open = false;
  event.currentTarget.querySelector("summary").focus();
}
// A menu closes when someone presses beside it.
document.addEventListener("pointerdown", (event) => {
  for (const menu of document.querySelectorAll("details:is(.more-of, .space)[open]")) if (!menu.contains(event.target)) menu.open = false;
  if (document.body.classList.contains("side-open") && !event.target.closest("#side, #all-pages")) spacePages.toggleSide();
});

// And when the keyboard goes on to what lies behind it.
document.addEventListener("focusin", (event) => {
  for (const menu of document.querySelectorAll("details:is(.more-of, .space)[open]")) if (!menu.contains(event.target)) menu.open = false;
});

async function signOut() {
  await fetch(inside("/sign-out"), { method: "POST" }).catch(() => null);
  location.assign("/");
}

function signedOut() {
  live.ended = true;
  live.wait?.abort();
  news("Your key has ended, or the server started again. Words that you typed are lost when you sign in again: copy them first.", "Sign in", () => location.reload());
}

function place(path, query) {
  if (path === "/") return { ask: () => askBoard(query), draw: drawBoard, fresh: freshBoard };
  if (path.startsWith("/t/")) {
    const name = TASKS + path.slice(3);
    return { ask: () => post("/api/chain", { task: name }), draw: drawTask, fresh: freshTask };
  }
  if (path === "/new") return { ask: () => askNew(query), draw: drawNew };
  if (path === "/agents") return { ask: askAgents, draw: drawAgents, fresh: () => again() };
  if (path === "/tips") return { ask: () => ask(`/api/tips?${new URLSearchParams({ scope: query.get("scope") ?? "" })}`), draw: drawTips, fresh: () => again() };
  if (path === "/plugins") return { ask: () => ask("/api/plugins"), draw: drawPlugins, fresh: () => again() };
  if (spacePages.inPages(path)) return spacePages.pagesPlace(path, query);
  if (path === "/people") return { ask: people.askPeople, draw: people.drawPeople, fresh: people.fresh };
  if (path === "/activity") return { ask: () => ask("/api/activity"), draw: drawActivity, fresh: freshActivity };
  return null;
}

/** Draws the page again from new data. Drafts stay by themselves, and the keyboard goes back to where it was. */
async function again() {
  const { turn } = state;
  const place = host.place(pathHere(), new URLSearchParams(location.search));
  const view = await place.ask();
  if (turn !== state.turn) return;
  // Only now: the person went on while the server answered.
  const [back, at] = [whereAmI(), scrollY];
  state.view = view;
  place.draw(view);
  scrollTo({ top: at, behavior: "instant" });
  back();
}

/** Remembers what has the keyboard, by what it is and not by the element, which is drawn anew. */
function whereAmI() {
  const element = document.activeElement;
  const main = $("main");
  if (!element || !main.contains(element) || element === main) return () => {};
  const name = (one) => `${one.tagName} ${one.dataset.name ?? one.getAttribute("href") ?? one.getAttribute("aria-label") ?? one.textContent}`;
  const wanted = name(element);
  const [from, to] = element.matches("textarea, input:not([type=radio], [type=checkbox])") ? [element.selectionStart, element.selectionEnd] : [];
  return () => {
    const found = [...main.querySelectorAll("a, button, input, textarea, select, summary")].find((one) => name(one) === wanted);
    found?.focus({ preventScroll: true });
    if (found && from !== undefined && from !== null) found.setSelectionRange(from, to);
  };
}

/** A box whose words stay when the page is drawn again. `slot` names what they are about. */
function draft(slot, props, tag = "textarea") {
  const box = h(tag, { "data-name": slot, ...props, oninput: () => drafts.set(slot, box.value) });
  box.value = drafts.get(slot) ?? props.value ?? "";
  return box;
}

/** Sends something once, however often the button is pressed. Returns the answer, or nothing if it was refused. */
async function send(event, path, body) {
  const pressed = event?.currentTarget;
  if (pressed) pressed.disabled = true;
  try {
    return await post(path, body);
  } catch (error) {
    if (error.status !== 401) news(sentence(error.message));
    if (error.status === 409) await again().catch(() => null);
    return null;
  } finally {
    if (pressed) pressed.disabled = false;
  }
}

// ---- Live ----

const live = { at: null, wait: null, away: false, ended: false, late: false };

const head = async () => (await ask("/api/activity?since=9007199254740991")).upto;
const sleep = (time) => new Promise((done) => setTimeout(done, time));
const seen = () => document.hidden ? new Promise((done) => document.addEventListener("visibilitychange", done, { once: true })) : null;

/** Waits for changes as long as someone can see the page. A browser has few connections, and each hidden page would
    keep one. */
async function watch() {
  document.addEventListener("visibilitychange", () => { if (document.hidden) live.wait?.abort(); });
  let pause = 1000;
  while (!live.ended) {
    await seen();
    live.wait = new AbortController();
    try {
      if (live.at === null) {
        live.at = await head();
        await changed([]);
      }
      const { changed: found, upto, more } = await post("/v1/team/changed", { since: live.at, limit: 200, wait: live.away ? 0 : 50 }, live.wait.signal);
      if (live.away) {
        live.away = false;
        $("news").hidden = true;
      }
      if (found.length) await changed(found);
      // Only now. If the page could not ask for what is new, the same change must come again.
      live.at = upto;
      pause = 1000;
      // Many agents write all the time. One drawing for each second is enough.
      if (found.length && !more) await sleep(1000);
    } catch (error) {
      if (live.wait.signal.aborted) continue;
      // A fault of this page is no fault of the server, and must not end the watch.
      if (!error.status && !error.away) console.error(error);
      // The server does not know the place this page watched from: it was put back to an older state.
      if (error.status === 400 || error.status === 404) live.at = null;
      if (!live.away && error.away) news("The server does not answer. This page tries again by itself.");
      live.away ||= Boolean(error.away);
      await sleep(pause);
      pause = Math.min(pause * 2, 15000);
    }
  }
}

async function changed(found) {
  // A page of the space reads the list at the side by itself.
  if (!spacePages.inPages(pathHere())) spacePages.freshList(found).catch((error) => error.status || error.away ? null : console.error(error));
  const place = host.place(pathHere(), new URLSearchParams(location.search));
  if (!place) {
    // An artifact, or their list. The text never changes under the reader, so this only offers the new one.
    if (state.mark !== null && (!found.length || found.some(({ key: name }) => !isTask(name)))) await pulse();
    return;
  }
  // The page is still on its way. What it shows may be from before the change, so it is asked again.
  if (state.shown !== location.href) return later(found);
  // Nobody loses a half pressed choice or a selection because an agent did something.
  if (document.activeElement?.tagName === "SELECT" || !getSelection().isCollapsed) return later(found);
  try {
    await place.fresh?.(found);
  } catch (error) {
    // A refusal stays one. After any other failure the change is still to be shown.
    if (!error.status || error.status >= 500) throw error;
  }
}

/** Tries again when the person is done. */
function later(found) {
  if (live.late) return;
  live.late = true;
  setTimeout(() => {
    live.late = false;
    changed(found).catch((error) => error.away || error.status ? later(found) : console.error(error));
  }, 2000);
}

// ---- Board ----

const board = { lines: [], next: null, more: null };

function askOf(query, after, limit = PART) {
  const wanted = { limit, ...(after ? { after } : {}) };
  if (query.get("state")) wanted.stage = query.get("state");
  if (query.get("for")) wanted.for = query.get("for");
  if (query.get("by")) wanted.asked_by = query.get("by");
  if (query.get("scope")) wanted.scope = query.get("scope");
  return wanted;
}

async function askBoard(query) {
  const [tasks, waiting, home, { doubted }] = await Promise.all([
    post("/v1/team/board", { ...askOf(query), names: true }),
    post("/v1/team/board", { stage: "waiting", limit: 100 }),
    ask("/api/home"),
    ask("/api/doubts"),
  ]);
  return { tasks, waiting, home, doubted };
}

/** What is in doubt stands in rows of its own, and once is enough. */
const waits = ({ home, doubted }) => home.artifacts.filter((artifact) => !artifact.aside && artifact.standing === "waiting" && !artifact.moved.length && !artifact.needs_no_yes)
  .filter((artifact) => !doubted.some((one) => one.key === artifact.key && one.version === artifact.version))
  .sort((one, two) => two.recorded_at.localeCompare(one.recorded_at));

function drawBoard(view) {
  header();
  const query = new URLSearchParams(location.search);
  $("main").replaceChildren(h("div", { class: "team" },
    face(PLACE_LOOKS.board), h("div", { class: "title-row" }, h("h1", {}, "Board"), decides && link("/new", "New task")),
    cannotRead(view.home, "An artifact that waits may be missing here."),
    waitingPart(view), tasksPart(view, query)));
}

function waitingPart(view) {
  const [tasks, artifacts] = [view.waiting.lines, waits(view)];
  const { waiting: facts, waiting_total: many_ } = view.home;
  const { doubted } = view;
  const total = view.waiting.total + doubted.length + artifacts.length + many_;
  const rows = h("ul", { class: "rows" });
  const why = ({ state: { waiting } }) => waiting;
  const items = [
    ...tasks.map((line) => () => h("li", {}, h("a", { href: taskAddress(line.key), onclick: follow },
      h("span", { class: "name" }, withCode(line.title)), stage("waiting", "Needs an answer"),
      h("span", { class: "why" }, h("bdi", {}, start(why(line) ?? "", 400))),
      h("span", { class: "about" }, forAndBy(line), ago(line.changed_at))))),
    ...doubted.map(({ because, ...result }) => () => h("li", {}, h("a", { href: address(result.key, result.version), onclick: follow },
      h("bdi", { class: "name" }, view.home.artifacts.find((artifact) => artifact.key === result.key)?.title || result.key), stage("waiting", "In doubt"),
      h("span", { class: "why" }, "It used a tip that a person refused: ", key(because.key), ` version ${because.version}`),
      h("span", { class: "about" }, key(result.key), h("span", {}, `version ${result.version}`))))),
    ...artifacts.map((artifact) => () => artifactRow(artifact)),
    ...(many_ > facts.length ? [() => h("li", {}, h("a", { href: "/artifacts?facts=1", onclick: follow },
      h("span", { class: "name" }, `${many_.toLocaleString("en-GB")} facts wait for ${decides ? "you" : "a person"}`), stage("ready", "New")))]
      : facts.map((fact) => () => isTip(fact.value) ? h("li", {}, h("a", { href: amongTips(fact.key), onclick: follow },
        h("bdi", { class: "name" }, fact.key), stage("ready", "New"),
        h("span", { class: "why" }, "An agent wrote down what it learned."),
        h("span", { class: "about" }, "A tip", ago(fact.recorded_at)))) : h("li", {}, h("a", { href: address(fact.key), onclick: follow },
        h("bdi", { class: "name" }, fact.key), stage("ready", "New"),
        h("span", { class: "why" }, h("bdi", {}, start(fact.value, 200))),
        h("span", { class: "about" }, "A fact", ago(fact.recorded_at)))))),
  ];
  grow(rows, items, (make) => make(), 20);
  return h("section", { "aria-label": "Waits for a person" }, h("h2", {}, decides ? "Waits for you " : "Waits for a person ", h("span", { class: "soft" }, total)),
    total ? rows : h("p", { class: "soft" }, "Nothing waits. Agents go on by themselves."),
    view.waiting.total > tasks.length && h("p", { class: "soft small" }, link("/?state=waiting", `All ${view.waiting.total} tasks that wait`)));
}

const forAndBy = (line) => [line.for && h("span", {}, "for ", called.inLink(line.for)), line.scope && h("bdi", {}, `in ${line.scope}`), h("span", {}, "asked by ", called.inLink(line.asked_by))];

const boardAddress = (query, name, value) => {
  const next = new URLSearchParams(query);
  if (value) next.set(name, value);
  else next.delete(name);
  return `/${next.size ? `?${next}` : ""}`;
};

function tasksPart(view, query) {
  const { counts, agents = {}, askers = {}, scopes = {} } = view.tasks;
  const wanted = query.get("state") ?? "";
  const all = Object.values(counts).reduce((sum, count) => sum + count, 0);
  const chip = (name, words, count) => h("a", { class: "chip", href: boardAddress(query, "state", name), onclick: follow, "aria-current": wanted === name ? "true" : null }, words, " ", h("span", { class: "soft" }, count.toLocaleString("en-GB")));
  const choose = (name, words, names, any = "Anyone", say = (one) => called.words(one, false)) => {
    const chosen = query.get(name) ?? "";
    // A name from the address may have no open task any more, and must still be shown as chosen.
    const known = Object.entries(names);
    if (chosen && !Object.hasOwn(names, chosen)) known.unshift([chosen, 0]);
    return field(words, h("select", { "data-name": name, onchange: (event) => {
      history.pushState(null, "", inside(boardAddress(query, name, event.target.value)));
      open(false, () => document.querySelector(`select[data-name="${name}"]`));
    } }, h("option", { value: "" }, any), known.map(([one, count]) => h("option", { value: one, selected: one === chosen }, `${say(one)} (${count})`))));
  };
  const rows = h("ul", { class: "rows tasks" });
  const narrowed = wanted || query.get("for") || query.get("by") || query.get("scope");
  Object.assign(board, { lines: view.tasks.lines, next: view.tasks.next ?? null, rows, query: String(query) });
  rows.append(...board.lines.map(taskRow));
  const part = h("section", { "aria-label": "Tasks" }, h("h2", {}, "Tasks ", h("span", { class: "soft", id: "total" }, view.tasks.total.toLocaleString("en-GB"))),
    h("nav", { class: "chips", "aria-label": "How far they are" }, chip("", "All", all), Object.entries(STAGES).map(([name, words]) => chip(name, words, counts[name] ?? 0))),
    h("div", { class: "choices" }, choose("for", "For the agent", agents), choose("by", "Asked by", askers), choose("scope", "In the scope", scopes, "Anywhere", String)),
    board.lines.length ? rows : h("p", { class: "empty" }, narrowed ? "No task fits this choice." : decides ? "No tasks yet. Make one, and an agent with a key can claim it." : "No tasks yet."));
  moreRows(part);
  return part;
}

function taskRow(line) {
  const { claimed } = line.state;
  return h("li", {}, h("a", { href: taskAddress(line.key), onclick: follow },
    h("span", { class: "name" }, withCode(line.title)), stage(line.stage),
    h("span", { class: "about" }, forAndBy(line),
      claimed && h("span", {}, called.inLink(claimed.by), " works on it until ", when(claimed.until)),
      line.blocked_by?.length > 0 && h("span", {}, `waits for ${many(line.blocked_by.length, "task")}`), ago(line.changed_at))));
}

/** Asks for the next part when the reader comes near the end. The button is for whoever does not scroll. */
function moreRows(part) {
  const { rows } = board;
  const end = h("p", { class: "more" });
  const load = async () => {
    if (!board.next || board.busy) return;
    board.busy = true;
    try {
      const found = await post("/v1/team/board", askOf(new URLSearchParams(board.query), board.next));
      if (board.rows !== rows) return;
      // A task that moved while the reader scrolled may come twice.
      const known = new Set(board.lines.map((line) => line.key));
      const lines = found.lines.filter((line) => !known.has(line.key));
      rows.append(...lines.map(taskRow));
      board.lines.push(...lines);
      board.next = found.next ?? null;
      if (!board.next) watcher.disconnect();
      end.hidden = !board.next;
    } catch (error) {
      news(sentence(error.message));
    } finally {
      board.busy = false;
    }
    if (board.next) { watcher.unobserve(end); watcher.observe(end); }
  };
  end.append(button("Show more", load));
  end.hidden = !board.next;
  part.append(end);
  const watcher = new IntersectionObserver((found) => { if (found.some((entry) => entry.isIntersecting)) load(); }, { rootMargin: "600px" });
  if (board.next) watcher.observe(end);
}

/** Brings the rows that are there up to date. Rows that were not drawn yet come by scrolling. */
async function freshBoard() {
  if (board.lines.length > MOST_FRESH) return news("The board changed.", "Show it", () => open(true));
  const turn = state.turn;
  const query = new URLSearchParams(location.search);
  const many_ = board.lines.length;
  const view = await askBoard(query);
  while (view.tasks.next && view.tasks.lines.length < many_) {
    const more = await post("/v1/team/board", askOf(query, view.tasks.next, Math.min(200, many_ - view.tasks.lines.length)));
    view.tasks.lines.push(...more.lines);
    view.tasks.next = more.next;
  }
  if (turn !== state.turn || !getSelection().isCollapsed) return;
  const [back, at] = [whereAmI(), scrollY];
  state.view = view;
  drawBoard(view);
  scrollTo({ top: at, behavior: "instant" });
  back();
}

// ---- A task ----

/** What someone wants without its first line, if the title says exactly that already. */
function withoutFirst(goal, title) {
  const lines = goal.split("\n");
  const first = lines.findIndex((line) => line.trim());
  return first >= 0 && titleOf(lines[first]) === title ? lines.slice(first + 1).join("\n").trim() : goal;
}

function drawTask(view) {
  const { task, line, steps } = view.story;
  state.view = view;
  header(withoutTicks(task.title));
  const { claimed, waiting, dropped } = line.state;
  const row = (name, ...value) => h("div", {}, h("dt", {}, name), h("dd", {}, value));
  const inputs = task.inputs?.length > 0 && h("ul", { class: "plain-list" }, task.inputs.map((input) => h("li", {}, exact(input), input.newest && h("span", { class: "soft small" }, " (the newest at the claim)"), !input.version && h("span", { class: "soft small" }, " (the newest when it is claimed)"))));
  const outputs = task.outputs?.length > 0 && h("ul", { class: "plain-list" }, task.outputs.map((output) => h("li", {}, exact(output))));
  const part = (name, content) => content && h("section", { "aria-label": name }, h("h2", {}, name), content);
  const goal = withoutFirst(task.goal, task.title);
  // The task keeps how each page stood at its last claim. How it stands today is on its own page.
  const pages = task.applies?.length > 0
    ? h("ul", { class: "plain-list" }, task.applies.map((page) => h("li", {}, exact(page), h("span", { class: "soft small" }, page.approved ? " (approved at the claim)" : " (not approved at the claim)"))))
    : h("p", { class: "soft" }, steps.some((step) => step.state.claimed) ? "No page said how work is done there." : "The claim fixes the pages that say how work is done there.");
  $("main").replaceChildren(h("div", { class: "team task" },
    face(PLACE_LOOKS.task), h("h1", {}, withCode(task.title)),
    h("p", { class: "about" }, stage(line.stage)),
    waiting && h("div", { class: "alert question" }, h("strong", {}, "It waits for a person: "), h("bdi", { class: "words" }, waiting)),
    dropped !== undefined && h("div", { class: "alert bad" }, h("strong", {}, "It was dropped: "), h("bdi", { class: "words" }, dropped)),
    decides && acts(line),
    goal && part("What to do", h("p", { class: "words goal" }, withCode(goal))),
    h("dl", { class: "facts-of" }, [
      row("For", task.for ? called.who(task.for) : "any agent"),
      task.scope && row("Scope", link(boardAddress("", "scope", task.scope), key(task.scope))),
      row("Asked by", called.who(task.asked_by), ", ", when(task.asked_at)),
      claimed && row("In work", called.who(claimed.by), h("bdi", {}, ` (${claimed.instance})`), claimed.agent && [", ", exact(claimed.agent)], ", until ", when(claimed.until)),
      task.reason && row("Reason", h("bdi", {}, task.reason)),
      task.tries > 0 && row("Claimed", many(task.tries, "time"), " since a person last looked"),
      task.locks?.length > 0 && row("Locks", list(task.locks.map((name) => key(name)))),
      line.blocked_by?.length > 0 && row("Waits for", list(line.blocked_by.map((name) => taskLink(name, view.lines.find((one) => one.key === name)?.title)))),
    ].filter(Boolean)),
    task.note && part("Last words", h("p", { class: "words" }, withCode(task.note))),
    task.scope && part("Pages that applied", pages), part("Works from", inputs), part("Gave", outputs),
    view.lines.length > 1 && part("Before and after", chainPicture(view)),
    part("What happened", h("ol", { class: "list steps" }, [...steps].reverse().map(stepRow)))));
}

const STEP = (state_) => typeof state_ === "string" ? { open: "Open", done: "Done" }[state_] ?? state_ : { claimed: "Claimed", waiting: "Asked a person", dropped: "Dropped" }[Object.keys(state_)[0]];
const nameOf = (by) => by.person ?? by.agent;

const stepRow = (step) => h("li", {}, h("p", { class: "top" }, h("span", {}, h("strong", {}, STEP(step.state)), " by ", called.who(nameOf(step.by)), step.by.session && step.by.agent && h("bdi", {}, ` (${step.by.session})`)), when(step.at)),
  step.state.waiting && h("p", { class: "words" }, step.state.waiting), step.note && h("p", { class: "words small" }, step.note));

function acts(line) {
  const slot = `answer ${line.key}`;
  if (line.stage === "done" || line.stage === "dropped") {
    return h("p", { class: "row" }, link(`/new?like=${encodeURIComponent(line.key)}`, "Ask for it again"));
  }
  const waiting = line.stage === "waiting";
  const box = draft(slot, { "aria-label": waiting ? "Your answer" : "Why it is dropped", placeholder: waiting ? "Your answer, or why it is dropped" : "Why it is dropped", maxlength: 10000 });
  const answer = (drop) => async (event) => {
    if (!box.value.trim()) {
      news(drop ? "Say why, so that others know." : "An answer needs words.");
      return box.focus();
    }
    const done = await send(event, "/v1/team/answer", { task: line.key, saw: line.version, text: box.value, drop });
    if (!done) return;
    drafts.delete(slot);
    say(drop ? "The task is dropped." : "The task is open again.");
    await open(false, () => $("main"));
  };
  const act_ = h("section", { class: "card act", "aria-label": waiting ? "Answer" : "Drop this task" }, box,
    h("div", { class: "row" }, waiting && button("Answer and open again", answer(false), { class: "button main" }), button("Drop the task", answer(true))));
  if (waiting) return act_;
  return h("details", { class: "act", open: drafts.get(slot) ? true : null }, h("summary", {}, "Drop this task"), act_);
}

async function freshTask(found) {
  const chain = new Set([...state.view.lines.map((line) => line.key), state.view.story.line.key]);
  // A new task may come after this one, and only the server knows.
  if (!found.length || found.some(({ key: name }) => chain.has(name) || isTask(name))) await again();
}

// ---- The picture of a chain ----

const MOST_DRAWN = 60;

function chainPicture(view) {
  const here = view.story.line.key;
  const lines = [...view.lines];
  const cut = view.story.cut && h("p", { class: "soft small" }, "The chain is very long. A part of it is left out.");
  const more = view.more > 0 && h("p", { class: "soft small" }, `and ${view.more.toLocaleString("en-GB")} more that the tasks after this one also wait for.`);
  const named = (line) => h("li", {}, taskLink(line.key, line.title), " ", stage(line.key === here ? view.story.line.stage : stageOf(line)));
  if (lines.length > MOST_DRAWN) return [h("p", { class: "soft small" }, `${lines.length} tasks are too many for a picture.`), h("ul", { class: "plain-list long" }, lines.map(named)), more, cut];

  // Each task stands one step after the last one that it follows. A circle cannot be stored, but a loop here must end.
  const step = new Map(lines.map((line) => [line.key, 0]));
  for (let turn = 0; turn < lines.length; turn++) {
    let moved = false;
    for (const { from, to } of view.arrows) {
      if (step.get(to) <= step.get(from)) { step.set(to, step.get(from) + 1); moved = true; }
    }
    if (!moved) break;
  }
  const columns = [];
  for (const line of lines) (columns[step.get(line.key)] ??= []).push(line);
  const [wide, tall, gap, space] = [170, 52, 46, 14];
  const steps = columns.filter(Boolean);
  const height = Math.max(...steps.map((column) => column.length)) * (tall + space) - space + 8;
  const at = new Map();
  steps.forEach((column, x) => column.forEach((line, y) => at.set(line.key, { x: 4 + x * (wide + gap), y: 4 + (height - 8 - column.length * (tall + space) + space) / 2 + y * (tall + space) })));
  const width = steps.length * (wide + gap) - gap + 8;
  const arrows = view.arrows.map(({ from, to, asked }) => {
    const [one, two] = [at.get(from), at.get(to)];
    const [x1, y1, x2, y2] = [one.x + wide, one.y + tall / 2, two.x - 5, two.y + tall / 2];
    const half = (x1 + x2) / 2;
    return svg("path", { class: `arrow${asked ? " asked" : ""}`, d: `M${x1},${y1} C${half},${y1} ${half},${y2} ${x2},${y2}`, "marker-end": "url(#arrow-head)" });
  });
  const boxes = lines.map((line) => {
    const { x, y } = at.get(line.key);
    const name = line.key === here ? view.story.line.stage : stageOf(line);
    const own = line.key === here;
    return svg("a", { href: taskAddress(line.key), class: `node ${LOOKS[name]}${own ? " own" : ""}`, "aria-label": `${plain(line.title)}, ${STAGES[name]}${own ? ", this task" : ""}`, ...(own ? { "aria-current": "true" } : {}), onclick: follow, onfocus: showWhole },
      svg("title", {}, line.title),
      svg("rect", { x, y, width: wide, height: tall, rx: 6 }),
      svg("text", { x: x + 10, y: y + 21, class: "node-title" }, cutTo(line.title, 22)),
      svg("text", { x: x + 10, y: y + 39, class: "node-state" }, STAGES[name]));
  });
  const picture = h("div", { class: "chain", tabindex: width > 600 ? "0" : null, role: "group", "aria-label": "The tasks before and after this one" },
    svg("svg", { viewBox: `0 0 ${width} ${height}`, width, height },
      svg("defs", {}, svg("marker", { id: "arrow-head", viewBox: "0 0 8 8", refX: 6, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto" }, svg("path", { d: "M0,0 L8,4 L0,8 z", class: "arrow-head" }))),
      arrows, boxes));
  const asked = view.arrows.some((arrow) => arrow.asked) && h("p", { class: "soft small" }, "A dashed arrow means that the work of a task asked for the other.");
  requestAnimationFrame(() => { picture.scrollLeft = at.get(here).x + wide / 2 - picture.clientWidth / 2; });
  return [picture, asked, cut];
}

/** Cuts between whole characters, so that none is broken in two. */
/** A browser scrolls to a link that gets the keyboard, but not to one in a drawing that is partly in sight. A finger must not move it. */
function showWhole({ currentTarget: box }) {
  if (box.matches(":focus-visible")) box.scrollIntoView({ block: "nearest", inline: "nearest" });
}

const cutTo = (text, most) => { const all = [...text]; return all.length > most ? `${all.slice(0, most - 1).join("")}…` : text; };

/** A line in a chain has the state but not how far it is. */
function stageOf(line) {
  if (line.state === "done") return "done";
  if (line.state === "open") return line.blocked_by?.length ? "blocked" : "ready";
  return Object.keys(line.state)[0];
}

// ---- New tasks ----

const form = { shape: "one", tasks: [], wanted: null, more: false };
const SHAPES = { one: "One task", sequence: "One after another", together: "At the same time, then one that joins them" };

async function askNew(query) {
  if (!decides) throw Object.assign(new Error("your key may not ask for tasks here: ask a person whose key may approve"), { status: 403 });
  const like = query.get("like");
  const [agents, { scopes = {} }, chain] = await Promise.all([ask("/api/agents"), post("/v1/team/board", { names: true, limit: 1 }), like ? post("/api/chain", { task: like }) : null]);
  if (chain && form.like !== like) {
    const { title, goal: words, for: agent, scope = "", inputs = [] } = chain.story.task;
    const goal = titleOf(words) === title ? words : `${title}\n\n${words}`;
    Object.assign(form, { like, scope, needs_yes: chain.story.task.needs_yes === true, shape: "one", tasks: [{ goal, agent: agent ?? "" }], inputs: inputs.map((input) => input.key).join("\n") });
  }
  chooseAgent(query.get("for"));
  return { agents: agents.agents.map((agent) => agent.key).filter((name) => name.startsWith("agents/")), scopes: Object.keys(scopes) };
}

const empty = () => ({ goal: "", agent: "" });

/** The first line of what someone wants is what the task is called. */
function titleOf(text) {
  const line = text.split("\n").map((one) => one.replace(/^[\s#>*-]+/, "").replace(/\s+/g, " ").trim()).find(Boolean) ?? "";
  if ([...line].length <= 100) return line;
  const short = [...line].slice(0, 99).join("");
  return `${short.slice(0, short.lastIndexOf(" ") > 40 ? short.lastIndexOf(" ") : undefined)}…`;
}

/** Who can do it. A name that is chosen already stays, whether the list knows it or not. */
const whoDoes = (names, chosen, props) => h("select", { "aria-label": "Who does it", ...props }, h("option", { value: "" }, "Anyone"),
  [...new Set([...names, ...(chosen ? [chosen] : [])])].map((name) => h("option", { value: name, selected: name === chosen }, called.words(name))));

const seeFirst = (box) => h("label", { class: "check" }, box, h("span", {}, "I want to see it first"));

/** The page of an agent leads here with its name. What a person typed stays, and an empty task does not keep a name from
    before. */
function chooseAgent(wanted) {
  if (wanted === form.wanted) return;
  if (!form.tasks.length) form.tasks.push(empty());
  const [first] = form.tasks;
  if (wanted) first.agent = wanted;
  else if (first.agent === form.wanted && !first.goal) first.agent = "";
  form.wanted = wanted;
}

function drawNew(view) {
  header();
  if (!form.tasks.length) form.tasks.push(empty());
  const { shape, tasks } = form;
  const least = { one: 1, sequence: 2, together: 3 }[shape];
  while (tasks.length < least) tasks.push(empty());
  const shown = shape === "one" ? tasks.slice(0, 1) : tasks;
  const redraw = (focus) => { drawNew(view); (typeof focus === "function" ? focus() : document.querySelector(focus))?.focus(); };
  const label = (index) => shape === "one" ? "What do you need?" : shape === "together" && index === shown.length - 1 ? "Then, when all of them are done" : `Task ${index + 1}`;
  const block = (item, index) => {
    const goal = h("textarea", { required: true, rows: shape === "one" ? 6 : 3, maxlength: 100000, "data-name": `goal ${index}`, "aria-label": label(index), placeholder: "Say it in your own words, and what done looks like. The first line is its name.", oninput: () => { item.goal = goal.value; } });
    goal.value = item.goal;
    const agent = whoDoes(view.agents, item.agent, { "data-name": `agent ${index}`, onchange: () => { item.agent = agent.value; } });
    return h("section", { class: "wish" }, shape !== "one" && h("h2", {}, label(index)), goal, h("p", { class: "row" }, h("label", { class: "who-does" }, h("span", {}, "Who does it "), agent),
      shown.length > least && h("button", { type: "button", class: "plain", onclick: () => { tasks.splice(index, 1); redraw("[data-name='add']"); } }, "Take this one out")));
  };
  const add_ = () => {
    // The one that joins the others stays the last.
    const at = shape === "together" ? tasks.length - 1 : tasks.length;
    tasks.splice(at, 0, empty());
    redraw(`[data-name="goal ${at}"]`);
  };
  const inputs = h("textarea", { "data-name": "inputs", rows: 2, placeholder: "reports/weekly", oninput: () => { form.inputs = inputs.value; } });
  inputs.value = form.inputs ?? "";
  const yes = h("input", { type: "checkbox", "data-name": "needs yes", checked: form.needs_yes ? true : null, onchange: () => { form.needs_yes = yes.checked; } });
  const scope = h("input", { "data-name": "scope", list: "scopes", placeholder: "anywhere", oninput: () => { form.scope = scope.value; } });
  scope.value = form.scope ?? "";
  // What was chosen in it must not be out of sight.
  const more = h("details", { class: "act task-more", open: form.more || shape !== "one" || Boolean(form.scope || form.inputs), ontoggle: () => { form.more = more.open; } }, h("summary", {}, "More"),
    h("fieldset", { class: "shapes" }, h("legend", {}, "How many"), Object.entries(SHAPES).map(([name, words]) => h("label", {}, h("input", { type: "radio", name: "shape", value: name, checked: name === shape, onchange: () => { form.shape = name; redraw(`[value="${name}"]`); } }), words))),
    field(shape === "one" ? "Pages to work from, one address in each line" : "Pages to work from, for the first ones, one address in each line", inputs, "It gets the newest version of each."),
    field("Where it may write", scope, "Such as prices. It then writes only there and below it, and gets the pages that say how work is done there."));
  $("main").replaceChildren(h("form", { class: "team new", onsubmit: (event) => { event.preventDefault(); make(event, shown); } },
    face(PLACE_LOOKS.task), h("h1", {}, "New task"), shown.map(block),
    shape !== "one" && h("p", {}, button("Add a task", add_, { "data-name": "add" })),
    seeFirst(yes),
    h("p", { class: "row" }, h("button", { type: "submit", class: "button main" }, shown.length === 1 ? "Ask for it" : `Ask for these ${shown.length} tasks`)), more,
    h("datalist", { id: "scopes" }, view.scopes.map((name) => h("option", { value: name })))));
}

async function make(event, items) {
  const inputs = (form.inputs ?? "").split("\n").map((line) => line.trim()).filter(Boolean).map((name) => ({ key: name }));
  const last = items.length - 1;
  const scope = (form.scope ?? "").trim();
  const nameFor = (index) => `t${index + 1}`;
  const after = (index) => form.shape === "sequence" && index ? [nameFor(index - 1)] : form.shape === "together" && index === last ? items.slice(0, -1).map((_, other) => nameFor(other)) : [];
  // The box of the browser takes spaces for words, and a name is made of more.
  const unnamed = items.findIndex(({ goal }) => !titleOf(goal));
  if (unnamed >= 0) {
    news("Say in a few words what to do.");
    return document.querySelector(`[data-name="goal ${unnamed}"]`).focus();
  }
  const tasks = items.map(({ goal, agent }, index) => ({
    name: nameFor(index), title: titleOf(goal), goal, after: after(index),
    ...(agent ? { for: agent } : {}), ...(scope ? { scope } : {}), ...(after(index).length ? {} : { inputs }), ...(form.needs_yes ? { needs_yes: true } : {}),
  }));
  const made = await send({ currentTarget: event.target.querySelector("[type=submit]") }, "/v1/team/assign", { tasks });
  if (!made) return;
  Object.assign(form, { shape: "one", tasks: [], inputs: "", scope: "", needs_yes: false, like: null, wanted: null, more: false });
  say("The tasks are made.");
  history.pushState(null, "", inside(taskAddress(made.tasks[0])));
  open(true);
}

// ---- Agents and keys ----

let secret = null;

async function askAgents() {
  const [found, mine, keys] = await Promise.all([ask("/api/agents"), ask("/api/logins"), manages ? ask("/api/keys") : null]);
  return { ...found, mine, keys: keys?.keys ?? null, yours: keys?.yours };
}

const isGood = (line) => !line.ended_at && (!line.ends_at || Date.parse(line.ends_at) > Date.now());

function drawAgents(view) {
  header();
  const keys = Map.groupBy(view.keys ?? [], (line) => line.name);
  const known = new Set(view.agents.map((agent) => agent.key));
  const others = [...keys.keys()].filter((name) => !known.has(name)).map((name) => ({ key: name, works: [], works_total: 0 }));
  const all = [...view.agents, ...others];
  const part = (name, wanted, none) => {
    const found = all.filter((one) => one.key.startsWith("people/") === wanted).sort((one, two) => one.key.localeCompare(two.key));
    if (!found.length && !none) return null;
    const holder = h("div", { class: "cards" });
    grow(holder, found, (one) => agentCard(one, keys.get(one.key) ?? [], view), 40);
    return h("section", { "aria-label": name }, h("h2", {}, name), found.length ? holder : h("p", { class: "soft" }, none));
  };
  $("main").replaceChildren(h("div", { class: "team" }, face(PLACE_LOOKS.agents), h("h1", {}, "Agents"),
    secret && secretCard(), manages && keyForm(view), loginsPart(view.mine),
    part("Agents", false, "No agent yet. An agent needs a key, and what it is stands in an artifact below agents/."), part("People", true)));
}

function agentCard(agent, keys, view) {
  const { version, approved, standing } = agent;
  const newer = version && approved && approved !== version;
  const what = !version ? "It has no description of itself." : [
    approved ? [link(address(agent.key, approved === version ? null : approved), `Version ${approved}`), " is approved."] : agent.taken_back ? "A person took back every approved version, so it gets no task until one is approved." : "No version is approved.",
    approved !== version && [" ", link(address(agent.key), `Version ${version}`), standing === "refused" ? " was refused." : " waits for a person."],
    newer && [" ", link(`/w/${agent.key}?since=${approved}&side=1`, "Compare them")],
  ];
  const good = keys.filter(isGood);
  const old = keys.length - good.length;
  // Who takes a name does not end the keys that others have for it.
  const before = agent.owner ? good.filter((line) => line.owner !== agent.owner).length : 0;
  return h("article", { class: "card agent", "aria-label": agent.key }, h("h3", {}, agentPages.agentAddress(agent.key) ? link(agentPages.agentAddress(agent.key), h("bdi", {}, agent.title || agent.key)) : h("bdi", {}, agent.title || agent.key)), agent.title && h("p", { class: "soft small" }, key(agent.key)),
    !agent.key.startsWith("people/") && h("p", {}, what),
    !agent.key.startsWith("people/") && (agent.owner || agent.by_hand) && h("p", { class: "small" }, agent.owner ? ["Its owner is ", h("bdi", {}, agent.owner), agent.owner === me.name && " (you)", "."] : "Its key was made by hand."),
    (agent.works_total > 0 || !agent.key.startsWith("people/")) && h("p", { class: "small" }, agent.works_total ? h("span", { class: "state working" }, `Works on ${many(agent.works_total, "task")}`) : h("span", { class: "soft" }, "Works on nothing now.")),
    agent.works.length > 0 && h("ul", { class: "plain-list small" }, agent.works.map((work) => h("li", {}, taskLink(work.task, work.title), h("span", { class: "soft" }, " ", h("bdi", {}, work.instance), work.agent && `, version ${work.agent.version}`, ", until ", when(work.until))))),
    agent.works_total > agent.works.length && h("p", { class: "soft small" }, `The first ${agent.works.length} are shown.`),
    before > 0 && h("p", { class: "alert" }, `${many(before, "key")} from before `, h("bdi", {}, agent.owner), ` took this name still ${before === 1 ? "works" : "work"}. Until you end ${before === 1 ? "it" : "them"} below, someone else can work under this name.`),
    view.keys && h("div", {}, good.length ? h("ul", { class: "plain-list small" }, good.map((line) => keyRow(line, view))) : h("p", { class: "soft small" }, "It has no key that works."),
      old > 0 && h("p", { class: "soft small" }, `${many(old, "key")} ended.`)));
}

/** The key or login that a person is about to end, and where on the page they pressed. */
let ending = null;

/** What logged in through the person who looks. Everyone has this part, whatever their role. */
function loginsPart({ logins, agents }) {
  const [part, none] = ["Your computers and agents", "No computer or agent is logged in through you."];
  const cards = logins.map((login) => h("article", { class: "card agent" },
    h("h3", {}, login.computer === null ? "A computer without a name" : h("bdi", {}, login.computer)),
    h("div", { class: "small" }, h("span", { class: "soft" }, "Logged in ", when(login.made_at), login.ends_at && [", ends ", when(login.ends_at)]), " ",
      endLogin(login.id, "computer", login.computer ?? "a computer without a name", login.agents)),
    login.agents.length ? agentLogins(login.agents) : h("p", { class: "soft small" }, "No agent is logged in on it.")));
  if (agents.length) cards.push(h("article", { class: "card agent" }, h("h3", {}, "With your own key, not through a computer"), agentLogins(agents)));
  return h("section", { "aria-label": part }, h("h2", {}, part), cards.length ? h("div", { class: "cards" }, cards) : h("p", { class: "soft" }, none));
}

const agentLogins = (agents) => h("ul", { class: "plain-list small" }, agents.map((agent) => h("li", {}, key(agent.name), ", logged in ", when(agent.made_at), " ", endLogin(agent.id, "agent", agent.name, []))));

function endLogin(id, kind, name, agents) {
  const mark = `login ${id}`;
  if (ending !== mark) return h("button", { type: "button", class: "plain", "data-name": mark, "aria-label": `End the login of ${name}`, onclick: () => askToEnd(mark) }, "End it");
  const close = () => { ending = null; drawAgents(state.view); $("main").focus(); };
  return h("div", { class: "alert bad" }, h("p", {}, "Once you end it, ", h("bdi", {}, name), " is refused until someone logs in there again."),
    agents.length > 0 && [h("p", {}, `${many(agents.length, "agent")} on it ${agents.length === 1 ? "ends" : "end"} too:`), h("ul", { class: "plain-list small" }, agents.map((agent) => h("li", {}, key(agent.name))))],
    h("p", { class: "row" }, button(`End this ${kind}`, async (event) => {
      const pressed = event.currentTarget;
      pressed.disabled = true;
      let late = false;
      try {
        const { ended } = await post("/api/logins/end", { id });
        say(ended.length > 1 ? `${many(ended.length, "login")} ended.` : "The login has ended.");
      } catch (error) {
        pressed.disabled = false;
        if (error.status !== 404) return error.status === 401 ? null : news(sentence(error.message));
        late = true;
      }
      ending = null;
      await open(false, () => $("main"));
      // Opening the page clears the news.
      if (late) news("This login has ended already.");
    }, { class: "button main" }), button("Keep it", close, { "data-name": "keep" })));
}

/** Asks the person, and names what runs there now. No change of a fact tells this page that an agent logged in. */
async function askToEnd(mark) {
  ending = mark;
  try {
    await again();
  } catch (error) {
    ending = null;
    return error.status === 401 ? null : news(sentence(error.message));
  }
  const keep = document.querySelector("[data-name='keep']");
  if (keep) return keep.focus();
  if (ending !== mark) return;
  ending = null;
  news("This login has ended already.");
}

/** Every good key that came from this one, and so ends with it. */
function cameFrom(id, keys) {
  const direct = keys.filter((line) => line.parent === id && isGood(line));
  return direct.flatMap((line) => [line, ...cameFrom(line.id, keys)]);
}

function keyRow(line, view) {
  const own = line.id === view.yours;
  const from = { hand: ", made by hand ", computer: ", the login of a computer, made ", agent: [", logged in through ", h("bdi", {}, line.owner), " "] }[line.kind];
  const about = [h("code", {}, line.id), ` may ${line.role}`, from, when(line.made_at), line.ends_at && [", ends ", when(line.ends_at)]];
  if (own) return h("li", {}, about, ". You are signed in with it.");
  if (ending !== line.id) return h("li", {}, about, " ", h("button", { type: "button", class: "plain", "aria-label": `End the key ${line.id}`, onclick: () => { ending = line.id; drawAgents(state.view); document.querySelector("[data-name='keep']")?.focus(); } }, "End it"));
  const below = cameFrom(line.id, view.keys);
  return h("li", { class: "alert bad" }, h("p", {}, "Whoever uses the key ", h("code", {}, line.id), " is refused from then on. This cannot be undone."),
    below.length > 0 && [h("p", {}, "What logged in with it ends too:"), h("ul", { class: "plain-list small" }, below.map((one) => h("li", {}, h("code", {}, one.id), " ", one.kind === "computer" ? "a computer of " : "", key(one.name))))],
    h("p", { class: "row" }, button("End this key", async (event) => {
      if (!await send(event, "/api/keys/end", { id: line.id })) return;
      ending = null;
      say(`The key ${line.id} has ended.`);
      open(false, () => $("main"));
    }, { class: "button main" }), button("Keep it", () => { ending = null; drawAgents(state.view); $("main").focus(); }, { "data-name": "keep" })));
}

const ROLES = { work: "work: claim tasks and propose", read: "read: only look", approve: "approve: decide and answer", manage: "manage: also make and end keys" };

function keyForm(view) {
  const name = draft("key name", { required: true, placeholder: "agents/writer", list: "names" }, "input");
  const role = h("select", { "data-name": "key role", onchange: () => drafts.set("key role", role.value) });
  // The server gives an agent no other role, so the form offers none.
  const offer = () => {
    const fits = Object.entries(ROLES).filter(([value]) => !name.value.trim().startsWith("agents/") || value === "work" || value === "read");
    const chosen = drafts.get("key role");
    role.replaceChildren(...fits.map(([value, words]) => h("option", { value }, words)));
    role.value = fits.some(([value]) => value === chosen) ? chosen : "work";
  };
  name.addEventListener("input", offer);
  offer();
  const days = draft("key days", { type: "number", min: 1, max: 3650, placeholder: "no end" }, "input");
  return h("details", { class: "act", open: drafts.has("key name") ? true : null }, h("summary", {}, "Make a key"),
    h("form", { class: "card", onsubmit: async (event) => {
      event.preventDefault();
      const made = await send({ currentTarget: event.target.querySelector("[type=submit]") }, "/api/keys/add", { name: name.value.trim(), role: role.value, ...(days.value ? { days: Number(days.value) } : {}) });
      if (!made) return;
      secret = made;
      ["key name", "key role", "key days"].forEach((slot) => drafts.delete(slot));
      open(false, () => document.querySelector(".secret"));
    } }, field("Name", name, "Of an agent, such as agents/writer, or of a person, such as people/ana"), field("What it may do", role, "Only a person can approve or manage."), field("Days until it ends", days),
    h("datalist", { id: "names" }, view.agents.map((agent) => h("option", { value: agent.key }))), h("p", { class: "row" }, h("button", { type: "submit", class: "button main" }, "Make the key"))));
}

function secretCard() {
  const box = h("input", { class: "code", readonly: true, "aria-label": "The new key", onfocus: () => box.select() });
  box.value = secret.secret;
  return h("section", { class: "card secret", tabindex: "-1", "aria-label": "The new key" }, h("h2", {}, "The key of ", h("bdi", {}, secret.key.name)),
    h("p", {}, "Copy it now. Nobody can see it again, also not here."), box,
    h("p", { class: "small" }, "An agent uses it at ", h("code", {}, `${location.origin}${SPACE}/mcp`), ", a person at ", h("code", {}, location.origin + SPACE), "."),
    h("p", { class: "row" }, button("Copy", async () => {
      try {
        await navigator.clipboard.writeText(secret.secret);
        say("The key is copied.");
        news("The key is copied.");
      } catch {
        box.focus();
        news("The browser did not allow it. The key is selected: copy it yourself.");
      }
    }, { class: "button main" }), button("I have it", () => { secret = null; drawAgents(state.view); $("main").focus(); })));
}

// ---- What agents learned ----

/** Whether the shown beginning of a value is that of a tip. */
const isTip = (value) => value?.startsWith('{"_tip":');

/** The page with a tip and its neighbours. */
const amongTips = (name) => {
  const scope = name.split("/").slice(0, -2).join("/");
  return scope ? `/tips?${new URLSearchParams({ scope })}` : "/tips";
};

/** The version that a person is about to refuse. */
let refusing = null;

function drawTips(view) {
  header();
  state.view = view;
  const chosen = new URLSearchParams(location.search).get("scope") ?? "";
  const known = Object.entries(view.scopes);
  if (chosen && !Object.hasOwn(view.scopes, chosen)) known.unshift([chosen, 0]);
  const choice = h("select", { "data-name": "scope", onchange: (event) => {
    const scope = event.target.value;
    history.pushState(null, "", inside(scope ? `/tips?${new URLSearchParams({ scope })}` : "/tips"));
    open(false, () => document.querySelector("select[data-name='scope']"));
  } }, h("option", { value: "" }, "Anywhere"), known.map(([scope, count]) => h("option", { value: scope, selected: scope === chosen }, `${scope} (${count})`)));
  const cards = h("div", { class: "cards" });
  grow(cards, view.tips, tipCard, 40);
  $("main").replaceChildren(h("div", { class: "team" }, face(PLACE_LOOKS.tips), h("h1", {}, "Tips"),
    h("p", { class: "soft" }, "What agents learned while they worked. When an agent claims a task, it gets those that fit."),
    h("div", { class: "choices" }, field("In the scope", choice)),
    view.tips.length ? cards : h("p", { class: "empty" }, chosen ? "Nobody has learned anything here yet." : "No agent has written a tip yet.")));
}

function tipCard(line) {
  const { key: name, version, reach, why, by, helped, judged, tip, used_by: users, newer } = line;
  const [look, gets] = { proven: ["approved", "Every agent gets it"], shadow: ["waiting", "Only its writer gets it"], retired: ["refused", "Nobody gets it"] }[reach];
  const wrote = (one) => h("bdi", {}, one ?? "someone");
  return h("article", { class: "card tip", "aria-label": name, tabindex: "-1" },
    h("h2", {}, h("bdi", {}, tip.title)),
    h("p", { class: "soft small" }, exact({ key: name, version }), ", written by ", wrote(by)),
    h("p", {}, h("span", { class: `state ${look}` }, gets), reach === "retired" ? `, because ${why}.` : reach === "shadow" && [" (", wrote(by), "), until a person approves it."]),
    h("p", {}, judged ? `Helped in ${helped} of ${judged} judged tasks.` : "Nobody judged a result yet."),
    partsOf(tip),
    users.length > 0 && [h("h3", {}, "Used by"), h("ul", { class: "plain-list small" }, users.map((one) => h("li", {}, h("bdi", {}, one.name), ` in ${many(one.tasks, "task")}`, one.owner && [", whose owner is ", h("bdi", {}, one.owner), one.owner === me.name && " (you)"])))],
    decides && judgeRow(name, version, { approve: reach !== "proven", refuse: reach !== "retired" }),
    newer && h("section", { class: "newer", "aria-label": `Version ${newer.version}` },
      h("h3", {}, `Version ${newer.version} waits for ${decides ? "you" : "a person"}`),
      h("p", { class: "soft small" }, exact({ key: name, version: newer.version }), ", written by ", wrote(newer.by)),
      newer.tip.title !== tip.title && h("p", {}, h("strong", {}, h("bdi", {}, newer.tip.title))),
      partsOf(newer.tip, tip),
      decides && judgeRow(name, newer.version, { approve: true, refuse: true })));
}

const PARTS = { when: "When", do: "Do", why: "Why", not_when: "Not when", ends_if: "It ends if" };

/** The parts of a tip. Next to an older one, those that are the same say so by their look. */
const partsOf = (tip, older) => h("dl", { class: "facts-of" }, Object.entries(PARTS).filter(([part]) => tip[part] || older?.[part]).map(([part, name]) =>
  h("div", {}, h("dt", {}, name), h("dd", { class: older && older[part] === tip[part] ? "words soft" : "words" }, tip[part] ?? "(taken out)", older && older[part] !== tip[part] && h("span", { class: "changed" }, "changed")))));

/** The decision about the version whose words stand above it. */
function judgeRow(name, version, { approve, refuse, words = `Approve version ${version}` }) {
  const redraw = () => host.place(pathHere(), new URLSearchParams(location.search)).draw(state.view);
  const mark = `${name} ${version}`;
  const decide_ = (act_, text) => async (event) => {
    const words = text?.() ?? "";
    if (act_ === "refuse" && !words.trim()) {
      news("Say what is wrong, so that its writer can do better.");
      return document.querySelector(`[data-name="why ${mark}"]`)?.focus();
    }
    if (!await send(event, "/v1/team/review", { key: name, saw: version, act: act_, text: words })) return;
    drafts.delete(`why ${mark}`);
    if (refusing === mark) refusing = null;
    say(`Version ${version} is ${act_ === "approve" ? "approved" : "refused"}.`);
    await open(false, () => document.querySelector(`article[aria-label="${name}"]`));
  };
  if (refuse && refusing === mark) {
    const box = draft(`why ${mark}`, { "aria-label": "What is wrong?", placeholder: "What is wrong?", maxlength: 10000 });
    return h("div", { class: "refusal" }, box, h("div", { class: "row" },
      button(`Refuse version ${version}`, decide_("refuse", () => box.value), { class: "button main", "data-name": `refuse ${mark}` }),
      button("Keep it", () => { refusing = null; redraw(); document.querySelector(`article[aria-label="${name}"]`)?.focus(); })));
  }
  const open_ = () => { refusing = mark; redraw(); document.querySelector(`[data-name="why ${mark}"]`)?.focus(); };
  return h("div", { class: "row" },
    approve && button(words, decide_("approve"), { class: "button main", "data-name": `approve ${mark}` }),
    refuse && button(`Refuse version ${version}`, open_, { "aria-label": `Refuse version ${version} of ${name}` }));
}

// ---- What tools the team added ----

/** The files that are open, and what was read of them. A version never changes, so nothing is read twice. */
const files = { open: new Set(), read: new Map() };

function drawPlugins(view) {
  header();
  state.view = view;
  const cards = h("div", { class: "cards" });
  grow(cards, view.plugins, pluginCard, 40);
  $("main").replaceChildren(h("div", { class: "team" }, face(PLACE_LOOKS.plugins), h("h1", {}, "Plugins"),
    h("p", { class: "soft" }, "Tools that the team added. Only the version that a person approved answers, and only on a computer where a person allowed it."),
    view.plugins.length ? cards : h("p", { class: "empty" }, "Nobody has added a tool yet.")));
}

const JUDGED = { approved: ["approved", "Approved"], waiting: ["waiting", "Waits for a person"], refused: ["refused", "Refused"] };

function pluginCard(line) {
  const { key: name, versions, problem, answered, failed, open: open_, last, triggers, seen } = line;
  const approved = versions.find((one) => one.state === "approved");
  const part = (one) => versionPart(name, one, one === approved ? null : approved?.version ?? null);
  return h("article", { class: "card tip", "aria-label": name, tabindex: "-1" },
    h("h2", {}, h("bdi", {}, name)),
    problem && h("p", { class: "alert bad" }, sentence(problem)),
    h("p", {}, `${many(answered, "question")} answered, ${failed} failed, ${open_} open.`),
    approved ? h("p", {}, seen ? ["The runner ", h("bdi", {}, seen.by), " was there last, ", when(seen.at), "."]
      : ["No runner took a question of this version yet. A person runs ", h("code", {}, `factkeep runner allow ${name}`), " on the computer of a runner."])
      : versions.length > 0 && h("p", { class: "alert" }, "No version is approved, so nothing answers."),
    // What waits for a decision stands before what was decided.
    versions.filter((one) => one.state === "waiting").map(part),
    Object.entries(triggers).map(([trigger, one]) => triggerPart(line, approved, trigger, one)),
    last.length > 0 && [h("h3", {}, "Asked last by agents and people"), askedList(last)],
    versions.filter((one) => one.state !== "waiting").map(part));
}

function triggerPart(line, approved, name, one) {
  const { by, why } = one.stopped ?? {};
  return h("section", { "aria-label": `The trigger ${name}` }, h("h3", {}, "Trigger ", h("bdi", {}, name)),
    h("p", {}, one.stopped ? stage("dropped", "Stopped") : stage("claimed", "Asks by itself"), ` It asked ${one.asked} of ${one.most} times today.`),
    why && h("p", { class: "alert" }, h("bdi", {}, sentence(why))),
    by === "failures" && (decides ? judgeRow(line.key, approved.version, { approve: true, words: `Approve version ${approved.version} again` })
      : h("p", { class: "soft small" }, "It starts again when a person approves the bundle again.")),
    askedList(one.last));
}

const askedList = (all) => h("ul", { class: "plain-list small" }, all.map((one) => h("li", {}, taskLink(one.task, one.title), " ",
  one.refused ? stage("dropped", "Answer refused") : one.stage === "dropped" ? stage("dropped", "Failed") : one.stage === "done" ? stage("done", "Answered") : stage(one.stage),
  " ", h("span", { class: "soft" }, "by ", called.who(one.asked_by), " "), when(one.asked_at),
  one.why && h("div", { class: "words" }, one.why))));

function versionPart(name, one, before) {
  const [look, words] = JUDGED[one.state];
  const { tools = {}, triggers = {} } = one.bundle ?? {};
  const on = (it) => (it.on === "time" ? `Every day at ${it.at} UTC` : it.on === "changed" ? `When a fact changes in ${it.scope}` : `When a person approves something in ${it.scope}`);
  const runs = (it) => (it.agent ? ["Answered by the agent ", h("bdi", {}, it.agent)] : ["Runs ", h("code", {}, it.run.join(" "))]);
  const more = (it) => [it.reads?.length > 0 && `, reads ${it.reads.join(", ")}`, it.env?.length > 0 && `, needs the settings ${it.env.join(", ")}`, it.first?.length > 0 && `, after ${it.first.join(", ")}`];
  const changed = one.files.filter((file) => file.change !== "same");
  const same = one.files.length - changed.length;
  return h("section", { class: "newer", "aria-label": `Version ${one.version}` },
    h("h3", {}, link(address(name, one.version), `Version ${one.version}`), " ", h("span", { class: `state ${look}` }, words)),
    h("p", { class: "soft small" }, "Written by ", h("bdi", {}, one.by ?? "someone"), " ", when(one.at), one.decided_by && [`. ${words} by `, h("bdi", {}, one.decided_by), " ", when(one.decided_at)]),
    one.problem && h("p", { class: "alert bad" }, sentence(one.problem)),
    h("dl", { class: "facts-of" },
      Object.entries(tools).map(([tool, it]) => h("div", {}, h("dt", {}, h("bdi", {}, tool)), h("dd", { class: "words" }, it.about, h("div", { class: "soft small" }, runs(it), more(it))))),
      Object.entries(triggers).map(([trigger, it]) => h("div", {}, h("dt", {}, h("bdi", {}, trigger)), h("dd", { class: "words" }, `${on(it)}, it asks ${it.ask}: ${it.question}`)))),
    before !== null && h("p", {}, `${many(changed.length, "file")} ${changed.length === 1 ? "differs" : "differ"} from version ${before}${same ? `, and ${same} ${same === 1 ? "is" : "are"} the same` : ""}.`),
    changed.map((file) => filePart(name, one.version, before, file)),
    decides && judgeRow(name, one.version, { approve: one.state !== "approved" && !one.problem, refuse: one.state !== "refused" }));
}

/** One file, read when someone opens it. What changed since the approved version is marked. */
function filePart(name, version, since, { path, change }) {
  const words = { new: " (new)", changed: " (changed)", gone: " (gone)" }[change];
  if (change === "gone") return h("p", {}, h("bdi", {}, path), words);
  const mark = `${name} ${version} ${since} ${path}`;
  const place = h("div", { class: "opened" });
  const show = async () => {
    const query = new URLSearchParams({ key: name, version, path, ...(since === null ? {} : { since }) });
    if (!files.read.has(mark)) {
      place.replaceChildren(h("p", { class: "soft" }, "Opening…"));
      try {
        files.read.set(mark, await ask(`/api/file?${query}`));
      } catch (error) {
        return place.replaceChildren(h("p", { class: "alert bad" }, sentence(error.message)));
      }
    }
    const found = files.read.get(mark);
    place.replaceChildren();
    drawOpened(place, { key: name, version, since, path, source: found.source, title: path }, found);
  };
  const box = h("details", { open: files.open.has(mark) ? true : null, ontoggle: () => {
    if (!box.open) return files.open.delete(mark);
    files.open.add(mark);
    if (!place.hasChildNodes()) show();
  } }, h("summary", { "data-name": `file ${mark}` }, h("bdi", {}, path), words), place);
  // Drawn at once, so that the page keeps its height when it is drawn again.
  if (box.open && files.read.has(mark)) show();
  return box;
}

// ---- Activity ----

function drawActivity(view) {
  header();
  state.view = view;
  const rows = h("ol", { class: "rows activity", id: "changes" }, view.changed.map(changeRow));
  $("main").replaceChildren(h("div", { class: "team" }, face(PLACE_LOOKS.activity), h("h1", {}, "Activity"),
    h("p", { class: "soft" }, "The last change of each thing, the newest first. New ones appear by themselves."),
    view.changed.length ? rows : h("p", { class: "empty" }, "Nothing has happened yet."),
    view.total > view.changed.length && h("p", { class: "soft small" }, `The newest ${view.changed.length} of ${view.total} are shown.`)));
}

function changeRow(one) {
  const who = h("strong", {}, called.who(nameOf(one.by), false));
  const words = one.words && h("p", { class: "words small soft" }, start(one.words, 300));
  const about = (...what) => h("li", { "data-key": one.key }, h("p", { class: "top" }, h("span", {}, who, " ", what), ago(one.at)), words);
  if (one.is === "task") {
    const did = { open: "opened", claimed: "claimed", waiting: "asks a person about", done: "finished", dropped: "dropped" }[one.state];
    return about(did, " ", taskLink(one.key, one.title));
  }
  if (one.is === "review" && one.of) return about({ approve: "approved", refuse: "refused", comment: one.version > 1 ? "settled a comment on" : "commented on" }[one.act], " ", exact(one.of));
  const did = one.version === 1 ? "made" : `wrote version ${one.version} of`;
  return about(did, " ", link(address(one.key), h("bdi", {}, one.title || one.key)));
}

async function freshActivity() {
  const [turn, old] = [state.turn, state.view];
  const fresh = await ask(`/api/activity?since=${old.upto}`);
  if (turn !== state.turn || !fresh.changed.length) return;
  const rows = $("changes");
  if (!rows) return again();
  const known = new Set(fresh.changed.map((one) => one.key));
  // Each thing stands here once, with its last change.
  [...rows.children].filter((row) => known.has(row.dataset.key)).forEach((row) => row.remove());
  const before = rows.getBoundingClientRect().height;
  rows.prepend(...fresh.changed.map((one) => { const row = changeRow(one); row.classList.add("fresh"); return row; }));
  // Who reads further down stays at the same line.
  if (scrollY > 200) scrollBy({ top: rows.getBoundingClientRect().height - before, behavior: "instant" });
  [...rows.children].slice(400).forEach((row) => row.remove());
  state.view = { ...old, upto: fresh.upto };
}

// ---- Who made an artifact ----

/** The task that gave the shown version, if one did. The server has checked it. */
const maker = (view) => state.also?.made.find((one) => one.version === view.version);

function fromTask(view) {
  const [found, doubt] = [maker(view), inDoubt(view)];
  return h("div", {}, found && h("p", { class: "origin" }, "Made in the task ", taskLink(found.task, found.title)),
    isTip(view.value) && h("p", { class: "origin" }, link(amongTips(view.key), "Read it as a tip")),
    /^(.+\/)?plugins\/[^/]+$/.test(view.key) && h("p", { class: "origin" }, link("/plugins", "See what its tools did")),
    doubt && h("p", { class: "alert" }, "This version is in doubt: a person refused a tip that was used for it."));
}

/** Why the shown version is in doubt, if it is. */
const inDoubt = (view) => state.also?.doubted.find((one) => one.version === view.version);

/** A result whose tip was refused, for a person to look at again. */
function doubtCard(view) {
  const doubt = inDoubt(view);
  if (!doubt) return null;
  const slot = `doubt ${view.key} ${view.version}`;
  const again_ = async (act_, text = "") => {
    if (!await act("/v1/team/review", { key: view.key, saw: view.version, act: act_, text }, act_ === "approve" ? `Version ${view.version} still holds.` : `Version ${view.version} is refused.`)) return;
    drafts.delete(slot);
    refusing = null;
    await open(false, () => document.querySelector(".decide"));
  };
  const card = h("section", { class: "card", "aria-label": "In doubt" }, h("h2", {}, "In doubt"),
    h("p", {}, "The task that made this version used ", exact(doubt.because), ", and a person refused that tip."));
  if (!decides) return card;
  if (refusing === slot) {
    const box = draft(slot, { "aria-label": "What is wrong?", placeholder: "What is wrong?", maxlength: 10000 });
    add(card, [box, h("div", { class: "row" }, button(`Refuse version ${view.version}`, () => {
      if (box.value.trim()) return again_("refuse", box.value);
      news("Say what is wrong, so that an agent can fix it.");
      return box.focus();
    }, { class: "button main", "data-name": "refuse in doubt" }), button("Cancel", () => { refusing = null; drawSide(); }))]);
    return card;
  }
  add(card, [h("div", { class: "row" }, button(`Version ${view.version} still holds`, () => again_("approve"), { class: "button main", disabled: view.unchecked || view.moved.length > 0 }),
    button(`Refuse version ${view.version}`, () => { refusing = slot; drawSide(); document.querySelector(`[data-name="${slot}"]`)?.focus(); })),
  (view.unchecked || view.moved.length > 0) && h("p", { class: "soft small" }, "What it rests on moved or cannot be checked, so it can only be refused.")]);
  return card;
}

function madeCard(view) {
  if (view.kind === "fact" || !state.also) return null;
  const found = maker(view);
  const by = view.versions.find((version) => version.version === view.version)?.wrote ?? [];
  return h("section", { class: "card", "aria-label": "Made by" }, h("h2", {}, "Made by"), found ? [
    h("p", {}, taskLink(found.task, found.title)),
    h("p", { class: "small" }, found.agent ? ["Worked: ", exact(found.agent)] : by.length > 0 && claims(by)),
    found.inputs.length > 0 && [h("p", { class: "soft small" }, "From these inputs:"), h("ul", { class: "plain-list small" }, found.inputs.map((input) => h("li", {}, exact(input))))],
  ] : h("p", { class: "small" }, by.length ? claims(by) : "someone", ", without a task"));
}
