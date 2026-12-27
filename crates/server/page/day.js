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

const day = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" });
const DRAFTS = "sys/drafts/";
const FOLDERS = "sys/folders/";

// Each line is a sentence of who did what. In the journal its parts are links. In Today the whole line is one.
const words_ = (words) => h("bdi", { class: "thing" }, words);
/** Whoever begins a sentence. A line that is a link holds nothing else to press. */
const whoDid = (name, isLink = true) => name === me.name ? h("strong", {}, "You") : h("strong", {}, isLink ? called.inLink(name) : called.who(name));
const folderName = (name) => name.startsWith(FOLDERS) ? name.slice(FOLDERS.length) : name;

/** What a page is called that a line is about. The server knows the titles of all that stands in a list. */
const titleIn = (one, name) => one.called?.[name] ?? called.place(name);

/** What a person calls this. `as` draws it, and `isNew` is for what stands there for the first time. */
function nameOfThing(name, title, as, isNew = false) {
  if (agentPages.agentAddress(name)) return [isNew ? "a handbook for " : "the handbook of ", as(called.inLink(name))];
  if (name.startsWith(FOLDERS)) return ["what comes in from the folder ", as(folderName(name))];
  if (/(^|\/)playbooks\//.test(name)) return ["the playbook ", as(title || name)];
  return [as(title || name)];
}

/** Who wrote one version, or that the folder brought it. */
function wrote({ by: who, page: { key: name, version }, title, trashed, folder }, as = words_, asFolder = words_, isLink = true) {
  const thing = nameOfThing(name, title, as, version === 1);
  if (folder) {
    const from = [" the folder ", asFolder(folderName(folder))];
    return trashed ? [thing, " went to the trash, as in", from] : version === 1 ? ["Brought in ", thing, " from", from] : [thing, " changed, from", from];
  }
  if (trashed) return [whoDid(who, isLink), " moved ", thing, " to the trash"];
  return [whoDid(who, isLink), name.startsWith(FOLDERS) && version === 1 ? " suggested " : version === 1 ? " wrote " : " changed ", thing];
}

/** Many pages that one folder brought are one sentence. */
function brought(folder, { pages, changed, trashed }, asFolder = words_) {
  const from = [" the folder ", asFolder(folderName(folder))];
  const fresh = pages - changed - trashed;
  const count = (number) => `${number.toLocaleString("en-GB")} ${number === 1 ? "page" : "pages"}`;
  if (fresh) return [`Brought in ${count(fresh)} from`, from, changed > 0 && `, and ${count(changed)} changed`, trashed > 0 && `, and ${count(trashed)} went to the trash`];
  if (changed) return [`${count(changed)} changed, from`, from, trashed > 0 && `, and ${count(trashed)} went to the trash`];
  return [`${count(trashed)} went to the trash, as in`, from];
}

/** What waits for a yes, and why. */
function wants(one) {
  const thing = { ...one, page: one };
  if (one.kind === "result") return [whoDid(one.by), " finished ", words_(withCode(one.title))];
  return [wrote(thing), one.kind === "page" && !one.trashed && ", which a person had approved"].flat();
}

async function askToday() {
  const [today, steps] = await Promise.all([post("/v1/team/today"), firstSteps.askSteps()]);
  return { ...today, steps };
}

function drawToday(view) {
  header();
  state.view = view;
  const part = (name, total, items, none, more) => h("section", { "aria-label": name }, h("div", { class: "title-row" }, h("h2", {}, `${name} `, h("span", { class: "soft" }, total)), more),
    items.length ? h("ul", { class: "rows" }, items.map((item) => h("li", {}, item))) : h("p", { class: "soft" }, none),
    total > items.length && h("p", { class: "soft small" }, `${items.length} of ${total.toLocaleString("en-GB")} are shown.`));
  const row = (href, sentence_, at, ...about) => h("a", { href, onclick: follow }, h("span", { class: "sentence" }, sentence_), ago(at), about);
  // A page gets its yes where it is read. One that cannot be read there leads on to where it can.
  const yes = view.yes.map((one) => row(/^(sys|agents)\//.test(one.key) ? address(one.key) : spacePages.pageAddress(one.key), wants(one), one.at, one.place && h("span", { class: "about" }, h("span", {}, "It goes to ", called.path(one.place)))));
  const questions = view.questions.map((line) => row(taskAddress(line.key), [line.for ? whoDid(line.for) : "An agent", " asks about ", words_(withCode(line.title))], line.changed_at,
    line.state.waiting && h("span", { class: "why" }, h("bdi", {}, start(line.state.waiting, 400)))));
  const seenAll = view.news.length > 0 && button("I have seen these", async (event) => {
    if (await send(event, "/v1/team/seen", { upto: view.upto })) await open(false, () => $("main"));
  });
  $("main").replaceChildren(h("div", { class: "team today" }, face(PLACE_LOOKS.today), h("div", { class: "title-row" }, h("h1", {}, "Today"), decides && link("/new", "New task")), h("p", { class: "soft" }, day.format(new Date())),
    firstSteps.reminder(view.steps),
    decides && part("Needs your yes", view.yes_total, yes, "Nothing waits for you."),
    ownChanges(view),
    part("Agents ask", view.questions_total, questions, "No agent asks anything."),
    part("New", view.news_total, view.news.map((one) => newsRow(one, row)), "Nothing is new since you last looked.", seenAll)));
}

/** Today is drawn again when something new comes. A list that was opened stays open. */
let ownIsOpen = false;

/** What this person changed after their own yes. It is only told, and asks for nothing. */
function ownChanges({ own = [], own_total: total = 0 }) {
  if (!total) return null;
  const to = (one) => link(spacePages.pageAddress(one.key), h("bdi", {}, one.title));
  if (total === 1) return h("p", { class: "own-changes soft small" }, "You changed ", to(own[0]), ", which you had approved, and nobody approved the new version.");
  return h("details", { class: "own-changes soft small", open: ownIsOpen, ontoggle: (event) => { ownIsOpen = event.target.open; } }, h("summary", {}, `You changed ${many(total, "page")} that you had approved, and nobody approved the new versions`),
    h("ul", {}, own.map((one) => h("li", {}, to(one)))), total > own.length && h("p", {}, `These are the first ${own.length}.`));
}

function newsRow(one, row) {
  if (one.kind === "folder") return row(address(one.folder), brought(one.folder, { pages: one.pages, changed: one.changed ?? 0, trashed: one.trashed ?? 0 }), one.at);
  if (one.kind === "answer") return row(`${spacePages.pageAddress(one.page.key)}#${one.question}`, [whoDid(one.by), " answered your question under ", words_(titleIn(one, one.page.key))], one.at);
  return row(spacePages.pageAddress(one.page.key), wrote(one), one.at);
}

// ---- The journal ----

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
  $("main").replaceChildren(h("div", { class: "team wide-page" }, face(PLACE_LOOKS.journal), h("h1", {}, "Journal"),
    h("p", { class: "soft" }, "What everyone did, the newest first. Nobody writes it: it is worked out from what is stored."),
    h("div", { class: "choices" }, field("Who", choice)),
    view.entries.length ? rows : h("p", { class: "empty" }, "Nobody did anything yet."), older));
}

/** A page of the journal leads to the version that it was about. */
const addressOfPage = ({ key: name, version }) => name.startsWith("sys/") ? address(name, version) : spacePages.pageAddress(name, version);
/** Pages by their titles. Where two would look the same, each says its name for programs too. */
function pagesOf(one, pages) {
  const titles = pages.map((page) => one.called?.[page.key]);
  const isAlike = called.alike(titles.filter(Boolean));
  // What is in no list, such as a page in the trash, has only its name.
  return pages.map((page, at) => link(addressOfPage(page), ...(page.key.startsWith(DRAFTS) ? ["a draft"] : !titles[at] ? [key(page.key)]
    : [h("bdi", { title: page.key }, titles[at]), isAlike(titles[at]) && h("span", { class: "machine" }, " ", page.key)])));
}

/** A folder brings its pages in parts. What follows on another by the same one and on the same day is one act for a
    person. A page that came in and then changed on that day came in. */
function entryRows(entries) {
  const joined = [];
  for (const one of entries) {
    const last = joined.at(-1);
    const goesOn = one.folder && last?.folder === one.folder && Boolean(last.trashed) === Boolean(one.trashed)
      && new Date(last.at).toDateString() === new Date(one.at).toDateString();
    if (!goesOn) {
      joined.push({ ...one, came: new Map(one.pages?.map((page) => [page.key, page])) });
      continue;
    }
    for (const page of one.pages) last.came.set(page.key, page);
    // The title is that of the first page only.
    if (last.came.size > 1) last.isMany = true;
  }
  return joined.map(entryRow);
}

/** What someone did, in one sentence. */
function sentenceOf(one, pages) {
  const [first] = pages;
  const as = (words) => link(first ? addressOfPage(first) : "/journal", h("bdi", {}, words));
  const asFolder = (words) => link(address(one.folder), h("bdi", {}, words));
  const who = whoDid(one.by, false);
  if (one.folder && pages.length > 1) return brought(one.folder, { pages: pages.length, changed: one.trashed ? 0 : pages.filter((page) => page.version > 1).length, trashed: one.trashed ? pages.length : 0 }, asFolder);
  if (one.judged) return [who, one.judged === "approved" ? " approved " : " refused ", nameOfThing(first.key, one.title, as)];
  if (one.act === "learned") return [who, " learned something: ", as(one.title)];
  if (one.act === "not_sure") return [who, " is not sure about ", taskLink(one.task, one.title)];
  if (one.under) return [who, " answered a question under ", link(spacePages.pageAddress(one.under), h("bdi", {}, titleIn(one, one.under)))];
  if (one.task) return [who, " finished ", taskLink(one.task, one.title)];
  // How a collection is shown is no page, and the server says it in words.
  if (!first) return [who, " ", one.words];
  if (one.words) return [who, " said about ", nameOfThing(first.key, one.title, as)];
  if (pages.length > 1) return [who, one.trashed ? ` moved ${many(pages.length, "page")} to the trash` : ` wrote ${many(pages.length, "page")}`];
  return wrote({ ...one, page: first }, as, asFolder, false);
}

function entryRow(one) {
  const pages = [...one.came.values()];
  const names = !one.folder && (pages.length > 1 || (one.task && !one.under && pages.length));
  return h("li", {}, h("p", { class: "top" }, h("span", { class: "sentence" }, sentenceOf(one, pages)), ago(one.at)),
    one.under && h("p", { class: "words small" }, h("bdi", {}, one.title)),
    one.words && (one.task || pages.length > 0) && h("p", { class: "words small" }, one.words),
    names && h("p", { class: "small soft" }, list(pagesOf(one, pages.slice(0, 3))), pages.length > 3 && ` and ${pages.length - 3} more`));
}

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
  if (path === "/today") return { ask: askToday, draw: drawToday, fresh: () => again() };
  if (path === "/journal") return { ask: () => askJournal(query.get("by")), draw: drawJournal, fresh: freshJournal };
  return andLooked(place(path, query), path, query);
};

return { entryRows };
})();
