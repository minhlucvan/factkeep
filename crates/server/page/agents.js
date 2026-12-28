// What an agent may do, the rule of a folder in words, and the folders of a space. It runs after `day.js`, uses the
// functions of `app.js` and `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

const agentPages = (() => {

/** The page of an agent, or none for a person and for whoever only has such a name. */
const agentAddress = (name) => (/^agents\/[^/]+$/.test(name) ? `/${name}` : null);

const PLACE = { sees: "It reads, and answers questions. It writes nothing. The server holds it to this.", writes: "It reads, does tasks and writes pages. It can never approve anything. The server holds it to this." };
const LEAVE = { no: "no", asks: "asks a person first", alone: "by itself" };

const mayWords = ({ place, tools }) => [h("p", {}, PLACE[place]), toolList(tools)];

function toolList(tools) {
  const all = Object.entries(tools);
  if (!all.length) return h("p", { class: "soft" }, "Its folder says nothing about tools on its computer.");
  return [h("dl", { class: "facts-of" }, all.map(([tool, leave]) => h("div", {}, h("dt", {}, h("bdi", {}, tool)), h("dd", {}, LEAVE[leave] ?? leave)))),
    h("p", { class: "soft small" }, "For its tools this is an instruction and no lock. In Claude Code with the plugin of Factkeep, a hook in its window refuses what is set to no. Without the plugin, nothing reminds it.")];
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

const [also, cards] = [host.also, host.cards];
host.also = async (name) => {
  if (!agentAddress(name)) return also(name);
  const [more, all] = await Promise.all([also(name), post("/v1/team/agents").catch(() => null)]);
  return { made: [], doubted: [], ...more, member: all?.agents.find((one) => one.agent === name) };
};
host.cards = (view) => [seatCard(view), ...cards(view)];
host.words = ruleOf;

return { agentAddress, askFolders, foldersPart, mayWords, ruleWords };
})();
