// What a person looks at first, the journal, and the yes to a draft. It runs after `pages.js` and `start.js`, uses the
// functions of `app.js` and `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

const dayPages = (() => {

// ---- What someone has seen ----

/** Says that this person has looked at a page. What came since the page was asked for stays new. */
const looked = (page, upto) => post("/v1/team/seen", { upto, page }).catch(() => null);

/** Whoever opens the newest version of a page has seen it. */
function andLooked(place, path, query) {
  const name = spacePages.inPages(path) && path !== spacePages.pageAddress() && !query.has("v") ? path.slice(spacePages.PAGES.length) : null;
  if (!name || !place) return place;
  return { ...place, ask: async () => {
    const upto = live.at;
    const view = await place.ask();
    if (upto !== null && (view.doc || view.elsewhere)) looked(name, upto);
    return view;
  } };
}

// ---- Today ----

const WANTS = { result: "A result", agent: "The handbook of an agent", folder: "The rule of a folder", playbook: "A playbook", page: "An approved page changed" };
const day = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" });
const by = (name) => name && called.inLink(name);

function drawToday(view) {
  header();
  state.view = view;
  const part = (name, total, items, none, more) => h("section", { "aria-label": name }, h("div", { class: "title-row" }, h("h2", {}, `${name} `, h("span", { class: "soft" }, total)), more),
    items.length ? h("ul", { class: "rows" }, items.map((item) => h("li", {}, item))) : h("p", { class: "soft" }, none),
    total > items.length && h("p", { class: "soft small" }, `${items.length} of ${total.toLocaleString("en-GB")} are shown.`));
  const row = (href, title, ...about) => h("a", { href, onclick: follow }, h("bdi", { class: "name" }, title), about);
  // A page gets its yes where it is read. One that cannot be read there leads on to where it can.
  const yes = view.yes.map((one) => row(/^(sys|agents)\//.test(one.key) ? address(one.key) : spacePages.pageAddress(one.key), one.title, stage("waiting", one.trashed ? "It went to the trash" : WANTS[one.kind] ?? one.kind),
    h("span", { class: "about" }, by(one.by), when(one.at), one.place && h("span", {}, "goes to ", key(one.place)))));
  const questions = view.questions.map((line) => row(taskAddress(line.key), line.title, stage("waiting", "Asks"),
    line.state.waiting && h("span", { class: "why" }, h("bdi", {}, start(line.state.waiting, 400))),
    h("span", { class: "about" }, by(line.for), when(line.changed_at))));
  const seenAll = view.news.length > 0 && button("I have seen these", async (event) => {
    if (await send(event, "/v1/team/seen", { upto: view.upto })) await open(false, () => $("main"));
  });
  $("main").replaceChildren(h("div", { class: "team today" }, h("div", { class: "title-row" }, h("h1", {}, "Today"), decides && link("/new", "New task")), h("p", { class: "soft" }, day.format(new Date())),
    decides && part("Needs your yes", view.yes_total, yes, "Nothing waits for you."),
    part("Agents ask", view.questions_total, questions, "No agent asks anything."),
    part("New", view.news_total, view.news.map((one) => newsRow(one, row)), "Nothing is new since you last looked.", seenAll)));
}

const fromFolder = (count) => `${many(count, "page")} from a folder`;

function newsRow(one, row) {
  if (one.kind === "folder") return row(address(one.folder), fromFolder(one.pages), h("span", { class: "about" }, key(one.folder), when(one.at), one.trashed > 0 && h("span", {}, `${one.trashed.toLocaleString("en-GB")} went to the trash`)));
  if (one.kind === "answer") return row(`${spacePages.pageAddress(one.page.key)}#${one.question}`, "An answer to your question", stage("approved", "Answer"), h("span", { class: "about" }, by(one.by), when(one.at), h("span", {}, "under ", key(one.page.key))));
  return row(spacePages.pageAddress(one.page.key), one.title, one.trashed ? stage("done", "In the trash") : one.page.version === 1 ? stage("ready", "New") : stage("done", "Changed"), h("span", { class: "about" }, by(one.by), when(one.at)));
}

// ---- The journal ----

const DRAFTS = "sys/drafts/";
const DID = { did: ["done", "Did"], learned: ["claimed", "Learned"], not_sure: ["waiting", "Not sure"] };
const PART_OF_JOURNAL = 50;

const partOfJournal = (who, before, limit = PART_OF_JOURNAL) => post("/v1/team/journal", { limit, ...(who ? { by: who } : {}), ...(before ? { before } : {}) });

async function askJournal(who) {
  const [{ entries, next }, { members }] = await Promise.all([partOfJournal(who), post("/v1/members")]);
  return { who, entries, next, names: [...new Set([...members.map((one) => one.name), ...(who ? [who] : [])])].sort() };
}

function drawJournal(view) {
  header();
  state.view = view;
  const older = h("p", { class: "row" });
  const rows = h("ol", { class: "rows journal" });
  const drawRows = () => {
    rows.replaceChildren(...entryRows(view.entries));
    older.replaceChildren(...(view.next ? [button("Show older", async (event) => {
      const more = await send(event, "/v1/team/journal", { limit: PART_OF_JOURNAL, before: view.next, ...(view.who ? { by: view.who } : {}) });
      if (!more || state.view !== view) return;
      view.entries.push(...more.entries);
      view.next = more.next;
      const first = rows.children.length;
      drawRows();
      rows.children[first]?.querySelector("a")?.focus({ preventScroll: true });
    })] : []));
  };
  drawRows();
  view.drawRows = drawRows;
  const choice = h("select", { "data-name": "by", onchange: () => {
    history.pushState(null, "", inside(`/journal${choice.value ? `?${new URLSearchParams({ by: choice.value })}` : ""}`));
    open(false, () => document.querySelector('[data-name="by"]'));
  } }, h("option", { value: "" }, "Everyone"), view.names.map((name) => h("option", { value: name, selected: name === view.who }, called.words(name))));
  $("main").replaceChildren(h("div", { class: "team" }, h("h1", {}, "Journal"),
    h("p", { class: "soft" }, "Who did, learned or asked what, the newest first. It is worked out from what is stored, so nobody writes it."),
    h("div", { class: "choices" }, field("Who", choice)),
    view.entries.length ? rows : h("p", { class: "empty" }, "Nobody did anything yet."), older));
}

const JUDGED_AS = { approved: "approved ", refused: "refused " };
/** A page of the journal leads to the version that it was about. */
const pageOf = ({ key: name, version }) => name.startsWith(DRAFTS) ? link(address(name, version), "a draft") : name.startsWith("sys/") ? exact({ key: name, version }) : link(spacePages.pageAddress(name, version), key(name));

/** A folder brings its pages in parts. What follows on another by the same one and on the same day is one act for a person. */
function entryRows(entries) {
  const joined = [];
  for (const one of entries) {
    const last = joined.at(-1);
    const goesOn = one.folder && last?.folder === one.folder && last.by === one.by && Boolean(last.trashed) === Boolean(one.trashed)
      && new Date(last.at).toDateString() === new Date(one.at).toDateString();
    if (goesOn) joined[joined.length - 1] = { ...last, pages: [...last.pages, ...one.pages.filter(({ key: name }) => !last.pages.some((page) => page.key === name))] };
    else joined.push(one);
  }
  return joined.map(entryRow);
}

const entryRow = (one) => h("li", {}, h("p", { class: "top" }, h("span", {}, stage(...DID[one.act] ?? ["", one.act]), " ", h("strong", {}, called.who(one.by)), " ", JUDGED_AS[one.judged],
  one.trashed && "moved to the trash: ", one.folder ? link(address(one.folder), fromFolder(one.pages.length)) : one.task ? taskLink(one.task, one.title) : h("bdi", {}, one.title)), when(one.at)),
one.words && h("p", { class: "words small" }, one.words),
one.pages?.length > 0 && h("p", { class: "small soft" }, list(one.pages.slice(0, 3).map(pageOf)), one.pages.length > 3 && ` and ${one.pages.length - 3} more`));

/** Reads as much again as the person had opened. */
async function freshJournal() {
  const view = state.view;
  const wanted = Math.max(view.entries.length, PART_OF_JOURNAL);
  const fresh = { entries: [], next: null };
  do {
    const part = await partOfJournal(view.who, fresh.next, Math.min(200, wanted + 1 - fresh.entries.length));
    fresh.entries.push(...part.entries);
    fresh.next = part.next;
  } while (fresh.next && fresh.entries.length <= wanted);
  if (state.view !== view) return;
  const first = !view.entries.length;
  Object.assign(view, fresh);
  if (first) drawJournal(view);
  else view.drawRows();
}

// ---- The yes to a draft ----

const taskOfDraft = (name) => TASKS + name.slice(DRAFTS.length, name.lastIndexOf("/"));

/** What a person chooses beside a yes to this draft. The words stay when the card is drawn again. */
function yesToDraft(view) {
  const draft_ = state.also?.draft;
  if (!view.key.startsWith(DRAFTS)) return null;
  const only = (...words) => ({ part: h("p", { class: "small" }, words), closed: true });
  if (!draft_) return only("Nobody can say now where this draft belongs. Open it again.");
  if (draft_.stands) return only("It stands at ", link(spacePages.pageAddress(draft_.stands.key), draft_.stands.key), ".");
  if (!draft_.is_done) return only("Its task is not finished, so it can still change.");
  if (view.standing === "approved") return only("It stays with its task.");
  const [slot, stays] = [`place ${view.key}`, `leave ${view.key}`];
  // A place can be longer than a phone is wide, and must be read whole. It has no line ends of its own.
  const place = h("textarea", { "data-name": "place", rows: 1, autocomplete: "off", spellcheck: "false", oninput: () => {
    if (/[\r\n]/.test(place.value)) place.value = place.value.replace(/[\r\n]+/g, "");
    drafts.set(slot, place.value);
  } });
  place.value = drafts.get(slot) ?? draft_.place;
  const leave = h("input", { type: "checkbox", "data-name": "leave", onchange: () => {
    drafts.set(stays, leave.checked);
    place.disabled = leave.checked;
  } });
  leave.checked = place.disabled = drafts.get(stays) === true;
  const why = h("p", { class: "alert", role: "alert", hidden: true });
  const approve = async () => {
    // What it rests on must still be as it was shown.
    const unmoved = Object.values(view.sources).filter((source) => source.latest).map(({ key: name, latest }) => ({ key: name, version: latest }));
    const to = leave.checked ? { leave: true } : { place: place.value.trim() };
    try {
      const { stands } = await quietly(post("/v1/team/review", { key: view.key, saw: view.version, act: "approve", unmoved, ...to }));
      [slot, stays].forEach((name) => drafts.delete(name));
      say(`Version ${view.version} is approved.`);
      if (stands) history.pushState(null, "", inside(spacePages.pageAddress(stands.key)));
      await open(Boolean(stands), () => $("main"));
    } catch (error) {
      if (error.more?.code !== "place_taken" && error.status !== 400) return news(sentence(error.message));
      why.textContent = error.more.code === "place_taken" ? `Something stands at “${plain(place.value.trim())}”, and a yes replaces nothing. Name another place, or leave the draft with its task.` : sentence(error.message);
      why.hidden = false;
      place.focus();
    }
  };
  return { approve, part: h("div", { class: "to-place" }, field("Where it goes", place), h("label", { class: "check" }, leave, " Leave it with its task"), why) };
}

const [place, also] = [host.place, host.also];
host.yes = yesToDraft;
host.also = async (name) => {
  const story = name.startsWith(DRAFTS) ? post("/v1/team/task", { task: taskOfDraft(name) }).catch(() => null) : null;
  const [more, found] = await Promise.all([also(name), story]);
  const draft_ = found?.task.drafts?.find((one) => one.key === name);
  return draft_ ? { made: [], doubted: [], ...more, draft: { ...draft_, is_done: found.line.stage === "done" || found.line.state === "done" } } : more;
};
host.place = (path, query) => {
  if (path === "/today") return { ask: () => post("/v1/team/today"), draw: drawToday, fresh: () => again() };
  if (path === "/journal") return { ask: () => askJournal(query.get("by")), draw: drawJournal, fresh: freshJournal };
  return andLooked(place(path, query), path, query);
};

return { entryRows };
})();
