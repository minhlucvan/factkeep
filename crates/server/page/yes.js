// The yes: what a person reads before they approve something, the yes and the no, and the comments. It stands on the
// page itself. The handbook of an agent, the rule of a folder and a draft are drawn as pages here too. It runs after
// `pages.js`, uses the functions of `app.js` and `team.js`, and keeps their rule: whatever anyone wrote only ever
// becomes text.
"use strict";

const yesPart = (() => {

/** What the part below the text is about: the review of the version that is read, and what else to say about it. */
let now = null;

const YES = "Yes, this is right";
const ID = "yes";
const byWhom = (name) => called.who(name);
/** The same where a sentence begins. */
const whom = (name) => name === me.name ? "You" : called.who(name);
/** Where all that is stored of one version is shown as it is stored. */
const storedAt = (name, version) => `${address(name, version)}&stored=1`;

// ---- Asking for what a yes needs to know ----

/** What the server knows for a decision about exactly this version. A page is read all the same if that fails. */
async function askFor({ key: name, version, approved }) {
  const get = (more) => ask(`/api/artifact?${new URLSearchParams({ key: name, ...more })}`);
  try {
    const review = await get({ version });
    const since = approved?.version;
    return since && since < version && review.since !== since ? await get({ version, since }) : review;
  } catch (error) {
    if (error.status === 401) throw error;
    return { problem: error.message };
  }
}

/** Whether this person is asked for a yes now. */
const isAsked = (view) => host.decides && Boolean(view.review) && !view.review.problem && (view.waits || view.approved?.own === true);

// ---- Above the text ----

/** What a person has to know before they trust a page: who approved it, and what changed since. */
function top(view) {
  const { approved: yes, review } = view;
  if (yes?.look) return lookAgain(view);
  if (yes?.version === view.version) return h("p", { class: "approved-by soft small" }, "Approved by ", byWhom(yes.by), ", ", when(yes.at));
  if (!review || review.problem) return null;
  if (yes?.own) return line(["You changed this after your yes, and nobody approved this version yet. ", yes.agents_get === yes.version
    ? `Agents still work by version ${yes.version}, which you approved.` : "Agents that open the page already read the new version."], host.decides && "Say yes to it");
  if (view.standing === "refused") return line([whom(review.decision.by), " said no to this version."], "Read why");
  if (view.waits) return line(host.decides ? "This waits for your yes. Read it first." : "This waits for the yes of a person.", host.decides && "Go to the yes");
  return null;
}

const line = (words, label) => h("p", { class: "yes-line" }, h("span", {}, words), label && button(label, () => jump(), { class: "plain" }));

function jump() {
  const part = $(ID);
  part.querySelector("details.quiet")?.setAttribute("open", "");
  part.scrollIntoView({ block: "center" });
  part.focus({ preventScroll: true });
}

/** Everything that is not as it was approved, each once. */
function sinceThen({ values, fields, words, moved, only }) {
  const { said, sourceOf } = spacePages;
  const fromTo = (name, one) => h("li", {}, name, one.now === undefined ? null : [": ", h("bdi", {}, said(one.was)), ", now ", h("strong", {}, h("bdi", {}, said(one.now)))]);
  const known = new Map(values.map((one) => [JSON.stringify([one.key, one.name, one.was, one.now]), one]));
  const list = [
    ...[...known.values()].map((one) => fromTo([sourceOf(one), one.name && [", ", h("bdi", {}, one.name)]], one.now === null ? {} : one)),
    ...moved.filter(({ key: name }) => !values.some((one) => one.key === name)).map(({ key: name }) => h("li", {}, sourceOf({ key: name }), ", which it rests on")),
    ...fields.map((one) => fromTo(h("bdi", {}, one.name), one)),
    words && h("li", {}, "the text"),
  ].filter(Boolean);
  return list.length || !only ? list : [h("li", {}, "what it rests on")];
}

function lookAgain(view) {
  const { approved: yes, may_approve: may, review } = view;
  const lost = view.values.some((one) => one.now === null) || view.moved.some((one) => one.version === null);
  const isNew = yes.version !== view.version;
  const still = button("Still right", async (event) => {
    if (await send(event, "/api/page/still", { key: view.key, saw: view.version, moved: view.moved })) await open(false, () => $("main"));
  }, { class: "button main" });
  const told = isNew && review && !review.problem ? covers(now) : [];
  return h("section", { class: "look-again", "aria-label": "Look again" },
    h("p", {}, h("strong", {}, "Look again. "), "Changed since ", byWhom(yes.by), " approved it, ", when(yes.at), ":"),
    h("ul", {}, sinceThen({ ...yes, values: view.values, moved: view.moved, only: isNew })),
    isNew && textBefore(view),
    told.length > 0 && coversBox(told),
    lost && h("p", {}, "Nobody can tell what some of its words say now. Bring the page up to date first, or ask an agent to."),
    may && h("div", { class: "row" }, !lost && still, review && !review.problem && button("No, something is wrong", refuse)));
}

/** What changed besides the text, with words for people in place of those of the store. */
function besides(review) {
  const kinds = (one) => KNOWN[one] ?? one;
  return alsoChanged({ ...review, also: (review.also ?? []).map((one) => one.name === "known by" ? { name: "where it comes from", was: kinds(one.was), now: kinds(one.now) } : one) });
}

/** The text before and now, right here. */
function textBefore({ key: name, approved: yes, review }) {
  const all = h("a", { href: `${address(name)}?since=${yes.version}&side=1`, onclick: follow }, "Both versions side by side");
  if (!review || review.problem || review.since !== yes.version || !review.blocks) return h("p", {}, all);
  const changed = review.blocks.filter((block) => block.change);
  return h("details", { class: "before-now" }, h("summary", {}, "See what changed"),
    besides(review),
    changed.length ? h("div", { class: "file" }, changed.map((block) => drawBlock(block, [], [], review.blocks))) : h("p", {}, "The words are the same."),
    h("p", { class: "small" }, all));
}

// ---- What a yes covers and the text does not show ----

/** Everything in the text of a page that its reader does not see: where links lead, their titles, and names of code. */
function unseenIn(doc) {
  const found = { links: new Map(), titles: new Set(), code: new Set() };
  const walk = (node) => {
    const words = node.text ?? node.attrs?.text ?? "";
    for (const { type, attrs } of node.marks ?? []) {
      if (type !== "link") continue;
      if (attrs.href.trim() !== words.trim()) found.links.set(attrs.href, `${found.links.get(attrs.href) ?? ""}${words}`);
      if (attrs.title) found.titles.add(attrs.title);
    }
    if (node.type === "codeBlock" && node.attrs.language) found.code.add(node.attrs.language);
    (node.content ?? []).forEach(walk);
  };
  walk(doc);
  return found;
}

const KNOWN_STATUS = ["proposed", "supported"];
const several = (names) => list([...names].map((name) => h("bdi", {}, name)));

/** Its evidence. A source can be a thing of this space, such as a question and the agent that answered it. */
const madeFrom = (given) => {
  const [quoted, bare] = [true, false].map((is) => given.filter((item) => Boolean(item.quote) === is));
  return [bare.length > 0 && list(bare.map((item) => called.thing(item.source))), quoted.length > 0 && evidence(quoted, Infinity)];
};

/** One line for each thing that a yes covers and that nobody sees in the text. An ordinary page has none. */
function covers({ review, doc, links = {}, onlyFolder = false }) {
  const { terms } = review;
  const { links: led, titles, code } = doc ? unseenIn(doc) : { links: new Map(), titles: [], code: [] };
  // Where a link to a page of this space leads, one press shows. Where another one leads, only its address says.
  const outside = [...led].filter(([to]) => !Object.hasOwn(links, to));
  const given = review.evidence.filter((item) => !host.shows(item));
  return [
    outside.length > 0 && ["Links that lead to ", list(outside.map(([to, words]) => [h("bdi", {}, to), words.trim() && [" (", h("bdi", {}, start(words.trim(), 60)), ")"]]))],
    [...titles].length > 0 && ["Words that show only when the mouse rests on a link: ", several(titles)],
    [...code].filter((name) => !/^[a-z]{1,12}$/.test(name)).length > 0 && ["Words beside its code: ", several(code)],
    !doc && review.left_out?.length > 0 && ["Words in its source that are not shown: ", h("bdi", {}, review.left_out.join(" ")), review.left_out.length >= 50 && " and maybe more"],
    review.title_cut && "The title is longer than it is shown",
    review.kind !== "fact" && review.text && !onlyFolder && ["What its writer says about it: ", h("span", { class: "words" }, h("bdi", {}, review.text))],
    review.kind === "fact" && review.text && ["The words with it: ", h("span", { class: "words" }, h("bdi", {}, review.text))],
    given.length > 0 && ["What it was made from: ", madeFrom(given)],
    review.sources_total > 0 && [review.sources_total === 1 ? "What it rests on: " : `The ${review.sources_total} things that it rests on: `,
      list(Object.values(review.sources).slice(0, 10).map(({ key: name, version, value }) => [called.thing(name, address(name, version)), `, version ${version}`, value !== undefined && [", ", h("bdi", {}, start(String(value), 60))]])), review.sources_total > 10 && " and more"],
    !KNOWN_STATUS.includes(terms.status) && `Its writer marked it as ${terms.status}`,
    terms.valid && ["It holds ", during(terms.valid)],
    terms.public_at && ["It is public since ", dated(terms.public_at)],
    terms.due && ["Someone should look at it again by ", dated(terms.due)],
  ].filter(Boolean);
}

const coversBox = (told) => h("div", { class: "covers" }, h("h3", {}, "Your yes also covers"), h("ul", {}, told.map((one) => h("li", {}, one))));

// ---- Below the text ----

/** What a yes means, in words, for a page. */
const forPage = (view) => view.trashed
  ? "Someone moved this page to the trash. Yes means that it can stay there. All its versions stay, and anyone who writes can bring it back."
  : "Yes means that people and agents can rely on this text as it stands now. When someone changes it, the new version needs its own yes.";

function foot(view) {
  if (!view.review) return null;
  return h("aside", { id: ID, class: "yes-part", "aria-label": "Your yes", tabindex: "-1" }, inFoot());
}

/** Remembers what the page is about, before its parts are drawn. */
function set(view, more = {}) {
  now = view.review ? { key: view.key, review: view.review, doc: view.doc, links: view.links, onlyFolder: view.only_words_of_folder === true, asked: isAsked(view), look: view.approved?.look, means: forPage(view), ...more } : null;
}

function inFoot() {
  const { key: name, review, asked, look, means } = now;
  const stored_ = h("p", { class: "small soft stored-as" }, h("a", { href: review.version ? storedAt(name, review.version) : address(name), onclick: follow }, "Versions, sources and how it is stored"));
  if (review.problem) return [h("p", { class: "alert bad" }, sentence(review.problem)), stored_];
  const { standing, decision } = review;
  const own = host.decides ? host.yes(review) : null;
  const isHere = decision?.version === review.version;
  const comments = commentsPart(review);
  if (!host.decides) return [isHere && verdict(review), !isHere && asked !== false && h("p", { class: "soft" }, "It waits for the yes of a person."), comments, stored_].filter(Boolean);
  if (state.refusing) return [refusing(), stored_];
  if (state.place) return [remark(state.place), comments, stored_];
  const alerts = warnings(review);
  const told = covers(now);
  const row = h("div", { class: "row" },
    standing !== "approved" && !own?.closed && !look && button(now.yes ?? YES, () => own ? own.approve() : decide("approve"), { class: "button main", disabled: review.unchecked || review.moved.length > 0 }),
    standing !== "refused" && !own?.closed && button("No", refuse),
    button("Comment", () => commentOnWhole()));
  const whole = [
    !look && standing !== "approved" && !own?.closed && h("p", {}, means),
    !look && told.length > 0 && coversBox(told),
    alerts.length > 0 && h("div", { class: "alerts" }, alerts),
    howMade(review, (name, version) => called.thing(name, address(name, version))),
    own?.part,
    row,
    review.unchecked ? h("p", { class: "soft small" }, "It can be approved when everything under it can be read.")
      : review.moved.length > 0 && standing !== "approved" && !look && h("p", { class: "soft small" }, "It can be approved when it is brought up to date with what it rests on."),
  ];
  if (asked && !look) return [h("h2", {}, "Is this right?"), verdict(review), whole, comments, stored_].flat().filter(Boolean);
  const label = standing === "approved" || look ? "Say no, or comment" : "Say yes or no, or comment";
  return [isHere && verdict(review), comments, h("details", { class: "quiet" }, h("summary", {}, label), add_(h("div", {}), whole), stored_)].filter(Boolean);
}

const add_ = (element, children) => {
  add(element, children);
  return element;
};

/** What was decided, by whom, and with which words. A decision about an older version says so. */
function verdict({ decision, standing, moved, version }) {
  if (!decision) return null;
  const said_ = decision.act === "approve" ? " said yes" : " said no";
  const isHere = decision.version === version;
  return h("div", { class: `state-of ${isHere ? standing : "before"}` },
    h("p", { class: isHere ? `state ${standing === "approved" && moved.length ? "moved" : standing}` : "soft small" }, whom(decision.by), said_, isHere ? null : ` to version ${decision.version}`, ", ", when(decision.recorded_at)),
    decision.words && h("p", { class: "words" }, h("bdi", {}, decision.words)));
}

function redraw(focus) {
  const part = $(ID);
  if (!part || !now) return;
  part.replaceChildren(...inFoot());
  if (focus) part.querySelector(focus)?.focus();
}

function refuse() {
  Object.assign(state, { refusing: true, place: null });
  redraw();
  const box = $(ID).querySelector("textarea");
  box.scrollIntoView({ block: "center" });
  box.focus({ preventScroll: true });
}

function refusing() {
  const said_ = words("What is wrong?", "refusal");
  return h("div", { class: "no" }, h("h2", {}, "What is wrong?"), h("p", { class: "soft" }, "Whoever wrote it reads this, and can mend it."), said_.box,
    h("div", { class: "row" }, button("Say no", () => {
      if (said_.box.value.trim()) return decide("refuse", said_);
      news("Say what is wrong first, so that someone can mend it.");
      said_.box.focus();
    }, { class: "button main" }), button("Cancel", () => { state.refusing = false; redraw("button"); })));
}

async function decide(act_, said_) {
  const { review } = now;
  const body = { key: review.key, version: review.version, shown: review.shown, act: act_, words: said_?.box.value ?? "" };
  if (!await act("/api/decide", body, act_ === "approve" ? "You said yes." : "You said no.")) return;
  said_?.sent();
  Object.assign(state, { refusing: false, place: null });
  await open(false, () => $(ID) ?? $("main"));
}

// ---- Comments ----

function commentsPart(review) {
  const [open_, done] = [true, false].map((is) => review.comments.filter((comment) => comment.open === is));
  if (!open_.length && !done.length && !review.comments_hidden) return null;
  return h("section", { class: "comments", "aria-label": "Comments" },
    h("h3", {}, open_.length ? many(open_.length, "open comment") : "Comments"),
    open_.length > 0 && h("ul", { class: "list" }, open_.map(commentLine)),
    review.comments_hidden > 0 && h("p", { class: "alert" }, `${many(review.comments_hidden, "older comment")} that no person wrote ${review.comments_hidden === 1 ? "is" : "are"} not shown.`),
    done.length > 0 && h("details", {}, h("summary", { class: "soft small" }, `${done.length} settled`), h("ul", { class: "list" }, done.map(commentLine))));
}

function commentLine(comment) {
  const { at, then } = comment;
  const about = at && (at.cell ? `${at.cell.row}, ${at.cell.column}` : at.element ? `Element ${at.element}` : then);
  return h("li", {},
    about && h("p", { class: "quoted" }, h("bdi", {}, start(about, 300)), comment.lost && h("span", { class: "soft" }, " (no longer in the text)")),
    h("p", { class: "words" }, h("bdi", {}, comment.words)),
    h("p", { class: "soft small row" }, h("span", {}, !comment.yours && h("strong", { class: "warn" }, "Not confirmed: "), byWhom(comment.by), ", ", when(comment.recorded_at)),
      comment.open && host.decides && button("Settle", async () => {
        if (await act("/api/settle", { key: comment.key }, "The comment is settled.")) await open(false, () => $(ID));
      }, { class: "plain" })));
}

function remark(place) {
  const said_ = words("Your comment", `comment ${JSON.stringify(place.at ?? null)}`);
  return h("div", { class: "remark", "aria-label": "Comment" }, h("h2", {}, place.at ? "Comment on these words" : "Comment on all of it"),
    place.shown && h("p", { class: "quoted" }, h("bdi", {}, start(place.shown, 300))), said_.box,
    h("div", { class: "row place" }, button("Save the comment", async () => {
      const { review } = now;
      if (!said_.box.value.trim()) {
        news("Write your comment first.");
        return said_.box.focus();
      }
      if (!await act("/api/comment", { key: review.key, version: review.version, shown: review.shown, at: place.at, words: said_.box.value }, "Your comment is saved.")) return;
      said_.sent();
      state.place = null;
      await open(false, () => $(ID));
    }, { class: "button main" }), button("Cancel", () => { state.place = null; redraw("button, summary"); })));
}

/** Offers a comment on the words that a person selected in the text of a page. */
function offer() {
  const selection = getSelection();
  if (!now?.doc || !now.review.blocks || !host.decides || selection.isCollapsed || !selection.rangeCount) return;
  const range = selection.getRangeAt(0).cloneRange();
  const text = $("text");
  const from = range.startContainer.parentElement?.closest("p, h2, h3, h4, h5, h6, li, td, th, pre");
  if (!from || !text?.contains(from) || from.closest(".look-again, .changed-fields, .yes-line, .hidden-notes")) return;
  // A comment is about words of one part.
  if (!from.contains(range.endContainer)) range.setEndAfter(from.lastChild);
  const quote = range.toString().trim();
  if (!quote) return;
  $("pick")?.remove();
  const place = placeOf(quote, from, range);
  const box = range.getBoundingClientRect();
  const it = button("Comment on this", () => {
    it.remove();
    getSelection().removeAllRanges();
    pick(place, quote, null);
    const words_ = $(ID).querySelector("textarea");
    words_.scrollIntoView({ block: "center" });
    words_.focus({ preventScroll: true });
  }, { id: "pick" });
  it.addEventListener("pointerdown", (event) => event.preventDefault());
  it.style.left = `${Math.max(8, Math.min(box.left + scrollX, scrollX + innerWidth - 170))}px`;
  it.style.top = `${box.bottom + scrollY + 6}px`;
  document.body.append(it);
}

/** Where these words are in what is stored. Words that the page draws in another way, such as a value that moved, have
    no place there, and then the comment is about the whole page. */
function placeOf(quote, from, range) {
  const lead = range.cloneRange();
  lead.selectNodeContents(from);
  lead.setEnd(range.startContainer, range.startOffset);
  const before = lead.toString().slice(-20);
  const places = now.review.blocks.filter((block) => block.change !== "gone" && block.text).flatMap(({ text }) => {
    const found = [];
    for (let at = text.indexOf(quote); at >= 0; at = text.indexOf(quote, at + 1)) found.push({ text, at });
    return found;
  });
  const one = places.find(({ text, at }) => text.slice(0, at).endsWith(before)) ?? (places.length === 1 ? places[0] : null);
  return one ? passage(one.text, one.at, one.at + quote.length) : null;
}

document.addEventListener("pointerup", () => setTimeout(offer));
document.addEventListener("keyup", (event) => { if (event.shiftKey || event.key === "Shift") offer(); });

// ---- What is read as a page although it is stored for programs ----

const FOLDERS = "sys/folders/";
const DRAFTS = "sys/drafts/";

/** Only the newest version, and only without a wish for another view. */
function readAs(view) {
  if (/[?&](stored|since|side)=/.test(location.search) || view.version !== view.latest || view.unreadable || view.too_large || view.gone) return null;
  if (agentPages.agentAddress(view.key) && view.kind === "folder") return { title: view.title, draw: drawHandbook };
  if (view.key.startsWith(FOLDERS) && view.kind === "fact") return { title: `The folder “${view.key.slice(FOLDERS.length)}”`, look: PLACE_LOOKS.folder, draw: drawRule };
  if (view.key.startsWith(DRAFTS) && view.kind === "document") return { title: view.title, draw: drawDraft };
  return null;
}

/** Draws it, or says that the usual page has to. The yes comes last, when all that it is about can be read. */
function drawAs(view) {
  const as = readAs(view);
  if (!as) return false;
  header(plain(as.title));
  drawn = { blocks: new Map(), frame: null };
  const text = h("article", { class: "page as-page", id: "text" }, face(as.look ?? lookOf(view.key)), h("h1", {}, h("bdi", {}, as.title)));
  const part = h("aside", { id: ID, class: "yes-part", "aria-label": "Your yes", tabindex: "-1" }, h("p", { class: "soft" }, "Opening…"));
  $("main").replaceChildren(text, part);
  now = { key: view.key, review: view, asked: view.standing === "waiting", means: "" };
  if (host.decides && view.standing === "waiting" && !host.yes(view)?.closed) text.append(line(view.before ? `Version ${view.before} counts until you say yes to this one.` : "This waits for your yes. Read it first.", "Go to the yes"));
  else if (view.standing === "approved") text.append(h("p", { class: "approved-by soft small" }, "Approved by ", byWhom(view.decision.by), ", ", when(view.decision.recorded_at)));
  else if (view.standing === "refused") text.append(line([whom(view.decision.by), " said no to this version."], "Read why"));
  Promise.resolve(as.draw(view, text)).then((more) => {
    if (state.view !== view) return;
    Object.assign(now, more);
    redraw();
  }).catch((error) => {
    if (error.status === 401 || state.view !== view) return;
    // Nobody says yes to what they could not read.
    add(text, [h("p", { class: "alert bad" }, sentence(error.message))]);
    part.replaceChildren(h("p", {}, h("a", { href: storedAt(view.key, view.version), onclick: follow }, "Read it as it is stored")));
  });
  return true;
}

// ---- The handbook of an agent ----

const BOOK = "AGENTS.md";
const RIGHTS = "agent.toml";

const fileOf = (view, path) => ask(`/api/file?${new URLSearchParams({ key: view.key, version: view.version, path, ...(view.since === null ? {} : { since: view.since }) })}`);

/** Whether this is a heading that says only the title, which stands above it already. Only the drawing leaves it out. */
const saysTitle = (block, { title, cites = [], comments = [] }) => {
  const same = (text) => (text ?? "").replace(/\s+/g, " ").trim();
  return block?.shape === "heading" && !block.change && !block.marks.length && same(block.text) === same(title) && ![...cites, ...comments].some((one) => one.spot?.block === block.n);
};

function drawFileOf(view, path, file) {
  const holder = h("div", { class: "file" });
  if (file.show !== "text") return h("p", { class: "alert bad" }, `${path} cannot be shown as text. Read it as it is stored before you decide.`);
  // Many handbooks begin with their own title.
  const twice = path === BOOK && saysTitle(file.blocks[0], view);
  add(holder, [file.not_compared && h("p", { class: "alert bad" }, `${sentence(file.not_compared)} Read all of it before you decide.`), file.blocks.slice(twice ? 1 : 0).map((block) => drawBlock(block, [], [], file.blocks)), leftOut(file)]);
  return holder;
}

/** The names of the files that are not as they were in the version before. */
function changedFiles({ blocks: [table] }) {
  const names = (rows) => (rows ?? []).map((row) => table.rows[row]?.[0]);
  return new Set([...names((table.cells ?? []).map(([row]) => row)), ...names(table.new_rows)].filter(Boolean));
}

async function drawHandbook(view, text) {
  const [table] = view.blocks;
  const paths = table.rows.map(([path]) => path);
  if (!paths.includes(BOOK)) throw new Error(`this folder has no ${BOOK}, so there is no handbook to read`);
  const member = state.also?.member;
  // The server says in words what the version that counts may do, and before the first yes the one that waits.
  const counts = member && (member.approved ?? member.waits) === view.version;
  const [book, rights] = await Promise.all([fileOf(view, BOOK), paths.includes(RIGHTS) ? fileOf(view, RIGHTS) : null]);
  const changed = view.since === null ? new Set() : changedFiles(view);
  const others = paths.filter((path) => path !== BOOK && path !== RIGHTS);
  add(text, [
    view.since !== null && h("p", { class: "soft small" }, changed.has(BOOK) ? `What changed since version ${view.since} is marked.` : `Its words are the same as in version ${view.since}.`),
    besides({ ...view, not_compared: null }),
    drawFileOf(view, BOOK, book),
    h("section", { "aria-label": "What it may do" }, h("h2", {}, "What it may do"),
      counts ? agentPages.mayWords(member.seat)
        : [member?.approved && [h("p", {}, `Version ${member.approved}, which counts now:`), agentPages.mayWords(member.seat), h("p", {}, h("strong", {}, changed.has(RIGHTS) ? "This version changes that. It says:" : "This version says:"))],
          rights ? drawFileOf(view, RIGHTS, rights) : h("p", {}, "This version says nothing about it.")],
      counts && rights && h("details", { class: "small" }, h("summary", {}, `As it is written in ${RIGHTS}`), drawFileOf(view, RIGHTS, rights))),
    (others.length > 0 || table.gone_rows?.length > 0) && h("section", { "aria-label": "What else is in its folder" }, h("h2", {}, "What else is in its folder"),
      h("p", {}, "Your yes covers these files too. ", h("a", { href: storedAt(view.key, view.version), onclick: follow }, "Read them")),
      h("ul", {}, others.map((path) => h("li", {}, h("bdi", {}, path), changed.has(path) && h("strong", {}, table.new_rows?.some((row) => table.rows[row]?.[0] === path) ? " (new)" : " (changed)"))),
        (table.gone_rows ?? []).map(([path]) => h("li", {}, h("del", {}, h("bdi", {}, path)), " is gone")))),
    h("p", { class: "small" }, link(agentPages.agentAddress(view.key), "The page of this agent")),
  ]);
  return { means: "Yes means that this agent can come in, and that it works by these words. When its folder changes, the new version needs its own yes." };
}

// ---- The rule of a folder ----

const ruleIn = async (name, version) => {
  const stored_ = await ask(`/api/content?${new URLSearchParams({ key: name, version, all: 1 })}`);
  return (stored_.fact ?? stored_).value?._folder;
};
const PARTS = new Set(["parts", "out", "held", "kept_by"]);
const sumOf = (rule) => rule.parts.reduce((sum, { files }) => sum + files, 0);
const nameOf = (path) => h("strong", {}, h("bdi", {}, path === "." ? "the whole folder" : path));
const number = (count) => count.toLocaleString("en-GB");

/** What a newer rule changes, each as a sentence. `null` stands for a change that has no words here. */
function ruleChanges(was, is) {
  const found = [];
  const by = (all) => new Map(all.map((one) => [one.path, one]));
  const [parts, before] = [by(is.parts), by(was.parts)];
  for (const [path, one] of parts) {
    const old = before.get(path);
    if (!old) found.push([nameOf(path), ` comes in too, to `, called.path(one.to), `: ${many(one.files, "file")}`]);
    else {
      if (old.to !== one.to) found.push([nameOf(path), " goes to ", called.path(one.to), ", and not to ", called.path(old.to), " any more"]);
      if (old.files !== one.files) found.push([nameOf(path), ` has ${number(one.files)} files, and had ${number(old.files)}`]);
    }
  }
  for (const path of before.keys()) if (!parts.has(path)) found.push([nameOf(path), " does not come in any more"]);
  const [out, outBefore] = [by(is.out ?? []), by(was.out ?? [])];
  for (const [path, one] of out) {
    const old = outBefore.get(path);
    if (!old) found.push([nameOf(path), " stays out: ", h("bdi", {}, one.why)]);
    else if (old.why !== one.why) found.push([nameOf(path), " still stays out, for another reason: ", h("bdi", {}, one.why)]);
  }
  for (const path of outBefore.keys()) if (!out.has(path)) found.push([nameOf(path), " was named to stay out, and is not any more"]);
  if (was.kept_by !== is.kept_by) found.push([called.who(is.kept_by), " keeps it in step, and not ", called.who(was.kept_by), " any more"]);
  if (!same(was.held, is.held)) found.push("The program counted again what it holds back. The numbers stand below");
  const rest = (rule) => Object.fromEntries(Object.entries(rule).filter(([name]) => !PARTS.has(name)).sort());
  const order = (all) => (all ?? []).map(({ path }) => path);
  if (!same(rest(was), rest(is)) || (!found.length && (!same(order(was.parts), order(is.parts)) || !same(order(was.out), order(is.out)) || !same(was, is)))) found.push(null);
  return found;
}

async function drawRule(view, text) {
  const [rule, was] = await Promise.all([ruleIn(view.key, view.version), view.since === null ? null : ruleIn(view.key, view.since)]);
  if (!Array.isArray(rule?.parts)) throw new Error("this rule cannot be read in words");
  const changes = was?.parts ? ruleChanges(was, rule) : null;
  const strange = Object.keys(rule).filter((name) => !PARTS.has(name));
  // The rule itself is compared in words above, so only what is stored around it is left.
  const around = (view.also ?? []).filter(({ name }) => name !== "value");
  add(text, [
    changes && h("section", { class: "rule-changes", "aria-label": "What changed" }, h("h2", {}, "What changed"),
      changes.length ? h("ul", {}, changes.map((one) => h("li", {}, one ?? ["Something changed that this page has no words for. ", h("a", { href: `${address(view.key)}?since=${view.since}`, onclick: follow }, "Read how it is stored")], one && "."))) : h("p", {}, `It says the same as version ${view.since}.`)),
    around.length > 0 && besides({ since: view.since, also: around }),
    h("div", { class: "rule-of-folder" }, agentPages.ruleWords(rule)),
    strange.length > 0 && h("p", { class: "alert bad" }, "This rule says more than this page knows: ", several(strange), ". Read how it is stored before you decide."),
  ]);
  const files = sumOf(rule);
  return { yes: files ? `Yes, bring ${files === 1 ? "this page" : `these ${number(files)}`} in` : YES,
    means: `Yes means that ${files === 1 ? "this file comes" : `these ${number(files)} files come`} in and stay in step with the folder on that computer, in both directions. Before your yes, nothing of this version moves.` };
}

// ---- A draft ----

async function drawDraft(view, text) {
  // The fields above the text stand there as on every page. Where they changed or have a source, they stay as written.
  const [first, ...rest] = view.blocks ?? [];
  const isPlain = first?.shape === "code" && !first.change && !first.marks.length && !view.cites.some((cite) => cite.spot?.block === first.n);
  const known = isPlain ? await ask(`/api/page?${new URLSearchParams({ key: view.key, version: view.version })}`).catch(() => null) : null;
  const fields = known?.version === view.version && known.doc.content[0]?.type === "front" ? spacePages.properties(known) : null;
  const holder = h("div", { class: "file" });
  add(text, [fields, holder, besides(view)]);
  if (view.cites?.some((cite) => cite.spot && !cite.spot.element)) holder.append(h("p", { class: "soft small" }, h("span", { class: "sample" }, "Underlined"), " places have a source. Press one to see it."));
  const shown_ = fields ? rest : view.blocks ?? [];
  const at = fields ? 0 : shown_.findIndex(({ shape }) => shape !== "code");
  const isTwice = shown_.length > 1 && at >= 0 && at < 2 && saysTitle(shown_[at], view);
  body(holder, view.blocks ? { ...view, blocks: isTwice ? shown_.filter((_, place) => place !== at) : shown_ } : view);
  return { means: "Yes means that this text is right as it stands here." };
}

// ---- Where the app shows it ----

const usual = host.side;
host.page = drawAs;
/** In place of the cards beside an artifact. A place with a source keeps its card, because it says where a number is from. */
host.side = (view, place) => {
  if (!$(ID)) return usual(view, place);
  return place?.at && view.sources && sourceOf(place.at) ? [placeCard(view, place), ...inFootWithout(place)] : inFoot();
};

function inFootWithout(place) {
  state.place = null;
  const parts = inFoot();
  state.place = place;
  return parts;
}

return { askFor, foot, isAsked, set, top };
})();
