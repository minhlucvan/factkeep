// The page of one agent, the rule of a folder in words, and the folders of a space. It runs after `day.js`, uses the
// functions of `app.js` and `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

const agentPages = (() => {

const AGENTS = "/agents/";
/** The page of an agent, or none for a person and for whoever only has such a name. */
const agentAddress = (name) => (/^agents\/[^/]+$/.test(name) ? `/${name}` : null);
const RESULTS = 5;
const MOST_RESULTS = 100;
/** How much of a handbook stands on the page of its agent. */
const MOST_SHORT = 400;

// ---- One agent ----

async function askAgent(name) {
  const [{ agents }, { agents: known }, { entries }] = await Promise.all([post("/v1/team/agents"), ask("/api/agents"), post("/v1/team/journal", { by: name, limit: 5 })]);
  const line = agents.find((one) => one.agent === name);
  if (!line) throw Object.assign(new Error(`there is no agent ${name}`), { status: 404 });
  const about = known.find((one) => one.key === name);
  // What counts is read here. What waits is read where a person decides on it.
  const version = line.approved ?? line.waits;
  const [book, start_] = await Promise.all([
    version ? ask(`/api/file?${new URLSearchParams({ key: name, version, path: "AGENTS.md" })}`).catch((error) => ({ problem: error.message })) : null,
    line.approved && line.stands !== "out" && me.role !== "read" ? post("/v1/start", { agent: name }).catch((error) => ({ problem: error.message })) : null,
  ]);
  return { name, line, about, version, book, start: start_, entries };
}

/** How it stands, in one word and in a sentence. */
function standing({ approved, stands, trial, quiet }) {
  if (stands === "out") return stage("dropped", "Let go");
  if (!approved) return stage("waiting", "Waits for a yes");
  if (trial) return stage("ready", `On trial, ${trial.good} of ${trial.results} good`);
  return quiet ? stage("blocked", "Quiet") : stage("claimed", "At work here");
}

function drawAgent(view) {
  header();
  state.view = view;
  drawn = { blocks: new Map(), frame: null };
  const { name, line, about } = view;
  const title = about?.title || name;
  document.title = `${plain(title)} · Factkeep`;
  // Who never started it has to do that first. Later a person comes to see what it is for and what it did.
  const starting = startPart(view);
  $("main").replaceChildren(h("div", { class: "team one-agent" }, face(signOf(name)), h("div", { class: "title-row" }, h("h1", {}, h("bdi", {}, title)),
      // One that only sees gets no tasks, and before a yes there is nobody to do one.
      decides && line.approved && line.stands !== "out" && line.seat.place === "writes" && link(`/new?${new URLSearchParams({ for: name })}`, "New task")),
    h("p", { class: "about" }, standing(line), h("span", {}, line.heard_at ? ["last heard from ", ago(line.heard_at)] : "never heard from yet"), called.exactly(name)),
    line.waits && h("p", { class: "alert" }, line.approved ? `Version ${line.waits} of its folder waits for a yes. Until then version ${line.approved} counts. ` : "Nobody approved its handbook yet, so it cannot come in. ",
      link(`/w/${name}`, decides ? "Read it and decide" : "Read it")),
    ...[trialPart(view), !line.heard_at && starting, bookPart(view), didPart(view), workPart(view), line.heard_at && starting, mayPart(line), standPart(view)].filter(Boolean)));
}

const part = (name, ...children) => h("section", { "aria-label": name }, h("h2", {}, name), children);

async function stand(event, name, stands, words) {
  if (!await send(event, "/v1/team/member", { agent: name, stands })) return;
  say(words);
  await open(false, () => $("main"));
}

const TEAM = "It is in the team. Its results need no yes of their own.";

/** How many results a person wants to read first. Five are enough for most. */
function trialButton(name, label, said) {
  const count = h("input", { type: "number", min: 1, max: MOST_RESULTS, value: RESULTS, "data-name": "results", "aria-label": "How many results" });
  return h("span", { class: "trial-of" }, button(label, (event) => {
    if (!count.reportValidity()) return;
    stand(event, name, { trial: { results: Number(count.value) } }, said);
  }), count, " results");
}

function trialPart({ name, line: { trial } }) {
  if (!trial) return null;
  const { good, results, sent_back: back, decide } = trial;
  return h("section", { class: "card", "aria-label": "On trial" }, h("h2", {}, "On trial"),
    h("p", {}, `Each of its results waits for a yes. ${good} of ${results} are good${back ? `, and ${back} went back to it` : ""}.`),
    decide && h("p", {}, h("strong", {}, "You have read enough to decide.")),
    decides && h("div", { class: "row" }, button("Into the team", (event) => stand(event, name, "team", TEAM), { class: decide ? "button main" : "button" }),
      decide && trialButton(name, "Read more:", "The trial goes on."),
      button("Let it go", (event) => stand(event, name, "out", "It gets no work any more."))));
}

/** What a person can change besides a trial. It stands last, because nobody needs it each day. */
function standPart({ name, line: { approved, stands, trial } }) {
  if (!decides || !approved || trial) return null;
  if (stands === "out") return part("In the team or not", h("p", {}, "It gets no work, and writes nothing."), h("div", { class: "row" }, button("Take it back into the team", (event) => stand(event, name, "team", TEAM))));
  return part("In the team or not", h("p", {}, "It is in the team. Its results count without a yes, if the task asks for none."),
    h("div", { class: "row" }, trialButton(name, "Put it on trial for", "Each of its results waits for a yes now."),
      button("Let it go", (event) => stand(event, name, "out", "It gets no work any more."))));
}

function startPart({ line, start: given }) {
  if (!given) return null;
  const words = given.text && h("pre", { class: "paste", tabindex: "0", "aria-label": "The text to paste" }, given.text);
  const text = given.problem ? h("p", { class: "alert" }, sentence(given.problem))
    : [h("p", {}, "Paste this into a new window of your program for agents, on any computer. It holds no key."), words, h("p", { class: "row" }, button("Copy", () => copy(given.text, words), { class: "button main" }))];
  if (!line.seat.window) {
    return part("Start it", h("p", {}, "It needs no window of its own. Another agent at work, such as admin, lets it answer beside itself."), h("details", { class: "act" }, h("summary", {}, "Give it a window all the same"), text));
  }
  return part("Start it", line.quiet ? text : h("details", { class: "act" }, h("summary", {}, "Start it in another window"), text));
}

const PLACE = { sees: "It reads, and answers questions. It writes nothing. The server holds it to this.", writes: "It reads, does tasks and writes pages. It can never approve anything. The server holds it to this." };
const LEAVE = { no: "no", asks: "asks a person first", alone: "by itself" };

const mayWords = ({ place, tools }) => [h("p", {}, PLACE[place]), toolList(tools)];
const mayPart = ({ seat }) => part("What it may do", mayWords(seat));

function toolList(tools) {
  const all = Object.entries(tools);
  if (!all.length) return h("p", { class: "soft" }, "Its folder says nothing about tools on its computer.");
  return [h("dl", { class: "facts-of" }, all.map(([tool, leave]) => h("div", {}, h("dt", {}, h("bdi", {}, tool)), h("dd", {}, LEAVE[leave] ?? leave)))),
    h("p", { class: "soft small" }, "For its tools this is an instruction and no lock. In Claude Code with the plugin of Factkeep, a hook in its window refuses what is set to no. Without the plugin, nothing reminds it.")];
}

function workPart({ about }) {
  const works = about?.works ?? [];
  return part("Works on now", works.length ? h("ul", { class: "plain-list" }, works.map((work) => h("li", {}, taskLink(work.task, work.title), h("span", { class: "soft small" }, " until ", when(work.until))))) : h("p", { class: "soft" }, "Nothing."),
    about?.works_total > works.length && h("p", { class: "soft small" }, `${works.length} of ${about.works_total} are shown.`));
}

const didPart = ({ name, entries }) => part("What it did last", entries.length ? h("ol", { class: "rows journal" }, dayPages.entryRows(entries)) : h("p", { class: "soft" }, "Nothing yet."),
  entries.length > 0 && h("p", { class: "small" }, link(`/journal?${new URLSearchParams({ by: name })}`, "All of it in the journal")));

function bookPart({ name, line, version, book }) {
  if (!version) return part("Its handbook", h("p", { class: "soft" }, "It has none. An agent with a login and no folder was made by hand."));
  const text = h("div", { class: "sheet" });
  if (book.problem) text.append(h("p", { class: "alert bad" }, sentence(book.problem)));
  else drawOpened(text, { key: name, version, path: "AGENTS.md", source: book.source, title: "AGENTS.md", since: null, blocks: [] }, book);
  // The first words of a handbook say what the agent is for. A heading such as "Role" does not.
  const first = book.blocks?.find(({ shape, text: words }) => ["paragraph", "item"].includes(shape) && words.trim());
  const about = h("p", { class: "soft small" }, line.approved ? `Version ${version}, which a person approved. ` : `Version ${version}, which nobody approved yet. `, link(`/w/${name}?v=${version}`, "All files of its folder"));
  if (!first) return part("Its handbook", about, text);
  return part("Its handbook", h("p", { class: "short" }, h("bdi", {}, start(first.text.trim(), MOST_SHORT))), h("details", { class: "act" }, h("summary", {}, "Read all of it"), about, text));
}

// ---- What a person reads before a yes ----

/** What an agent may do stands in a file of settings. Whoever decides on that version reads it in words. */
function seatCard(view) {
  const line = state.also?.member;
  if (!line || ![line.approved, line.waits].includes(view.version)) return null;
  // The server tells what counts now. A newer version can say something else.
  const later = line.approved && view.version !== line.approved;
  return h("section", { class: "card", "aria-label": "What it may do" }, h("h2", {}, "What it may do"),
    later && h("p", { class: "small" }, h("strong", {}, `Version ${line.approved}, which counts now, says:`)), h("p", { class: "small" }, PLACE[line.seat.place]), toolList(line.seat.tools),
    later && h("p", { class: "small" }, h("strong", {}, "This version can change that. Read its agent.toml before you say yes.")), h("p", { class: "small" }, link(agentAddress(view.key), "The page of this agent")));
}

// ---- The folders of a space ----

const FOLDERS = "sys/folders/";

/** The rule of a folder is stored for programs. A person reads which parts come in, where to, and what stays out. */
function ruleOf(view) {
  if (view.kind !== "fact" || !view.key.startsWith(FOLDERS)) return null;
  const holder = h("div", { class: "rule-of-folder" }, h("p", { class: "soft" }, "Opening…"));
  const plainly = (words) => holder.replaceChildren(h("p", { class: "value" }, words));
  ask(`${contentOf(view)}&all=1`).then((stored) => {
    const rule = (stored.fact ?? stored).value?._folder;
    if (!rule) return plainly(view.value);
    holder.replaceChildren(...ruleWords(rule));
  }).catch((error) => error.status === 401 ? null : plainly(view.value));
  return holder;
}

/** What the program itself holds back, for one and for more. The rule has only these reasons and their numbers. */
const HELD = {
  key: ["looks like a key or a login", "look like keys or logins"],
  hidden: ["has a name that begins with a dot", "have names that begin with a dot"],
  ignored: ["is ignored by Git", "are ignored by Git"],
  link: ["is a link", "are links"],
  too_large: ["is too large", "are too large"],
  no_text: ["is neither text nor a picture", "are neither text nor pictures"],
  bad_name: ["has a name that some computers do not allow", "have names that some computers do not allow"],
  other: ["stays for another reason, such as a file that cannot be read", "stay for other reasons, such as files that cannot be read"],
};

function heldPart(held) {
  const part_ = (...children) => h("section", { "aria-label": "What the program holds back" }, h("h2", {}, "What the program holds back"), children);
  const command = h("code", {}, "factkeep folder look FOLDER");
  if (!held) return part_(h("p", {}, "How many files it holds back is not known, because this rule does not say it. ", command, " lists them on the computer where the folder is."));
  if (!held.length) return part_(h("p", {}, "The program on that computer found nothing to hold back in these parts."));
  return part_(h("p", {}, "In these parts, as the program on that computer counted. A folder counts once, with all that is in it."),
    h("ul", { class: "plain-list" }, held.map(({ why, count }) => h("li", {}, h("strong", {}, count.toLocaleString("en-GB")), " ", (HELD[why] ?? HELD.other)[count === 1 ? 0 : 1]))),
    h("p", { class: "soft small" }, "Their names stay on that computer. ", command, " lists them there, with the path of the folder as FOLDER."));
}

const ruleWords = ({ parts, out = [], held, kept_by: keeper }) => [
  h("p", {}, "What is in these parts of the folder on the computer comes in and stays in step, in both directions. Everything else stays out."),
  h("div", { class: "wide" }, h("table", { "aria-label": "What comes in" }, h("thead", {}, h("tr", {}, ["In the folder", "Goes to", "Files"].map((name) => h("th", { scope: "col" }, name)))),
    h("tbody", {}, parts.map((one) => h("tr", {}, h("th", { scope: "row" }, h("bdi", {}, one.path === "." ? "the whole folder" : one.path)), h("td", {}, h("a", { href: spacePages.pageAddress(one.to), title: one.to, onclick: follow }, called.path(one.to))), h("td", { class: "number" }, one.files.toLocaleString("en-GB"))))))),
  out.length > 0 && h("h2", {}, "What stays out"),
  out.length > 0 && h("ul", { class: "plain-list" }, out.map((one) => h("li", {}, h("strong", {}, h("bdi", {}, one.path)), ": ", h("bdi", {}, one.why)))),
  heldPart(held),
  h("p", { class: "soft small" }, "Kept in step by ", called.who(keeper), "."),
].filter(Boolean);

/** The folders that someone suggested, for the page on which a person sets up the space. */
async function askFolders() {
  const { keys } = await post("/v1/store/scan", { scope: FOLDERS.slice(0, -1), page: { limit: 100 } });
  return Promise.all(keys.map((name) => ask(`/api/artifact?${new URLSearchParams({ key: name })}`)));
}

const foldersPart = (folders) => h("section", { "aria-label": "Folders" }, h("h2", {}, "Folders that come in"),
  folders.length ? h("ul", { class: "rows" }, folders.map((one) => h("li", {}, h("a", { href: address(one.key), onclick: follow }, h("bdi", { class: "name" }, lastName(one.key)),
    one.standing === "approved" ? stage("done", "In step") : one.standing === "refused" ? stage("dropped", "Refused") : stage("waiting", "Waits for a yes"),
    h("span", { class: "about" }, key(one.key), when(one.recorded_at))))))
    : h("p", { class: "soft" }, "None yet. Tell admin which folder on your computer has your pages. It suggests what comes in, and nothing moves before your yes."));
const lastName = (name) => name.slice(name.lastIndexOf("/") + 1);

// ---- Where the app shows them ----

const [place, also, cards] = [host.place, host.also, host.cards];
host.place = (path, query) => {
  if (!path.startsWith(AGENTS)) return place(path, query);
  const name = path.slice(1);
  return { ask: () => askAgent(name), draw: drawAgent, fresh: () => again() };
};
host.also = async (name) => {
  if (!agentAddress(name)) return also(name);
  const [more, all] = await Promise.all([also(name), post("/v1/team/agents").catch(() => null)]);
  return { made: [], doubted: [], ...more, member: all?.agents.find((one) => one.agent === name) };
};
host.cards = (view) => [seatCard(view), ...cards(view)];
host.words = ruleOf;

return { agentAddress, askFolders, foldersPart, mayWords, ruleWords };
})();
