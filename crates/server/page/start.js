// The page "Start": what to paste into an agent, and the place to type the code of a computer that wants in. It runs
// after `team.js`, uses its functions, and adds its page by itself.
"use strict";

/** What the person chose and typed. It stays while they look at other pages. */
const begin = { way: "begin", more: false, task: "", agent: "agents/helper", folder: "", typed: "", asked: null, name: "", done: null };

{
  const place = host.place;
  host.place = (path, query) => (path === "/start" ? { ask: askStart, draw: drawStart } : place(path, query));
}

async function askStart() {
  const [found, folders, admin] = await Promise.all([ask("/api/start"), agentPages.askFolders().catch(() => []), askAdmin()]);
  return { ...found, folders, admin };
}

const ADMIN = "agents/admin";
/** The text that the page after making a space shows. Without an admin that a person approved, there is none. */
async function askAdmin() {
  if (me.role === "read") return null;
  try {
    const { agents } = await post("/v1/team/agents");
    const line = agents.find((one) => one.agent === ADMIN);
    return line?.approved && line.stands !== "out" ? { quiet: line.quiet, text: (await post("/v1/start", { agent: ADMIN })).text } : null;
  } catch {
    return null;
  }
}

/** One word for a shell, whatever is in it. */
const shell = (words) => `'${words.replace(/\s+/g, " ").trim().replaceAll("'", "'\\''")}'`;
const agentName = () => (/^agents\/[a-z0-9._-]+(\/[a-z0-9._-]+)*$/.test(begin.agent) ? begin.agent : "agents/helper");
const isFolder = (path) => /^(\/|[A-Za-z]:[\\/])/.test(path) && !path.split(/[\\/]/).includes("..");

function pasted(way) {
  const words = begin.task.trim() || "WHAT YOU WANT DONE";
  // One pass, so that nothing that was typed is taken for a place to fill.
  return way.text.replace(/\{server\}|\{agent\}|"\{task\}"/g, (found) => ({ "{server}": location.origin + SPACE, "{agent}": agentName() })[found] ?? shell(words));
}

async function copy(text, box) {
  try {
    await navigator.clipboard.writeText(text);
    say("Copied.");
    news("Copied.");
  } catch {
    getSelection().selectAllChildren(box);
    news("The browser did not allow it. The text is selected: copy it yourself.");
  }
}

function drawStart(view) {
  header();
  state.view = view;
  const way = view.ways.find(({ name }) => name === begin.way) ?? view.ways[0];
  const text = h("pre", { class: "paste", tabindex: "0", "aria-label": "The text to paste", "data-name": "paste" });
  const more = morePart(view, way, text);
  $("main").replaceChildren(h("div", { class: "team start" }, face(PLACE_LOOKS.start), h("h1", {}, "Start"),
    h("section", { id: "join", class: "card", "aria-label": "Let a computer in" }, joinPart()),
    adminPart(view.admin),
    h("section", { class: "card", "aria-label": "Let an agent work in a project" }, h("h2", {}, "Let an agent work in a project"),
      h("p", {}, "This text is for any project. Paste it into your AI agent, such as Claude Code or Codex, in the folder of that project. The agent does the rest."),
      me.role === "read" && h("p", { class: "alert" }, "Your key may only read. So an agent that works for you here can read, and cannot write anything."), text,
      h("p", { class: "row" }, button("Copy", () => copy(text.textContent, text), { class: view.admin?.quiet ? "button" : "button main", "aria-label": "Copy the text for a project" }))),
    agentPages.foldersPart(view.folders), more, helpPart()));
}

function adminPart(admin) {
  if (!admin) return null;
  const text = h("pre", { class: "paste", tabindex: "0", "aria-label": "The text for admin", "data-name": "paste admin" }, admin.text);
  const paste = [text, h("p", { class: "row" }, button("Copy", () => copy(admin.text, text), { class: admin.quiet ? "button main" : "button", "aria-label": "Copy the text for admin" }))];
  return h("section", { class: "card", "aria-label": "Start admin" }, h("h2", {}, "Start admin"),
    h("p", {}, "This text is only for admin, the agent that looks after this space. It brings your folder in and prepares the other agents. Paste it into your AI agent in the folder of your project, in one window."),
    admin.quiet ? paste : [h("p", {}, stage("claimed", "At work"), " It was heard from a short while ago, so you need no second window."), h("details", { class: "act" }, h("summary", {}, "Show the text all the same"), paste)]);
}

/** What most people never need: another way to begin, a link instead of the text, and a timer. */
function morePart(view, way, text) {
  const link = h("a", { class: "button" }, "Open in Claude Code");
  const hint = h("p", { class: "soft small" }, "Write the whole path of the folder, from its beginning.");
  const fill = () => {
    text.textContent = pasted(way);
    const folder = begin.folder.trim();
    link.hidden = !isFolder(folder);
    hint.hidden = !link.hidden || !folder;
    link.href = `claude-cli://open?${[["q", text.textContent], ["cwd", folder]].map(([name, value]) => `${name}=${encodeURIComponent(value)}`).join("&")}`;
  };
  const box = (name, props) => {
    const input = h("input", { "data-name": name, ...props, oninput: () => { begin[name] = input.value; fill(); } });
    input.value = begin[name];
    return input;
  };
  const choice = ({ name, title, about }) => h("label", {}, h("input", { type: "radio", name: "way", value: name, checked: name === way.name, onchange: () => {
    begin.way = name;
    drawStart(view);
    document.querySelector(`[value="${name}"]`).focus({ preventScroll: true });
  } }), h("span", {}, h("strong", {}, title), h("span", { class: "soft small" }, about)));
  const part = h("details", { class: "act", open: begin.more, ontoggle: () => { begin.more = part.open; } }, h("summary", {}, "Something else"),
    h("fieldset", { class: "shapes ways" }, h("legend", {}, "What the text above asks for"), view.ways.map(choice)),
    way.name === "task" && field("What do you want done?", box("task", { maxlength: 2000, placeholder: "Compare the two offers in this folder" })),
    way.name === "next" && field("The agent that does it", box("agent", { maxlength: 200, autocapitalize: "none", spellcheck: "false" })),
    h("h2", {}, "Open Claude Code with the text"), field("The folder of your project", box("folder", { placeholder: "/path/to/project", autocapitalize: "none", spellcheck: "false" })), hint, h("p", { class: "row" }, link),
    h("p", { class: "soft small" }, "Nothing starts before you press Enter there. It works after you used Claude Code once on this computer."),
    timerPart());
  fill();
  return part;
}

/** Draws only this part, so that nothing else that was typed moves. */
function redrawJoin(focus) {
  const part = $("join");
  if (!part) return;
  part.replaceChildren(...joinPart().filter(Boolean));
  part.querySelector(focus)?.focus({ preventScroll: true });
  part.scrollIntoView({ block: "nearest" });
}

function joinPart() {
  const head = h("h2", {}, "Type the code that your agent shows");
  if (begin.done) {
    return [head, h("div", { role: "status", tabindex: "-1", class: "joined" }, begin.done === "allowed"
      ? [h("p", {}, h("strong", {}, "Your computer is in."), " Your agent goes on by itself. ", decides && link(spacePages.pageAddress(), "See what comes next")),
        h("p", { class: "small" }, "What it makes appears under ", link("/today", "Today"), ". There you approve or refuse it. You can end this login at any time under ", link("/agents", "Agents"), ".")]
      : h("p", {}, h("strong", {}, "It was refused."), " That computer got nothing, and its code works no more.")),
    h("p", { class: "row" }, button("Type another code", () => { begin.done = null; redrawJoin("input"); }))];
  }
  if (begin.asked) return [head, ...decidePart()];
  const box = h("input", { class: "code", "data-name": "code", "aria-label": "The code", placeholder: "BCDF-GHJK", required: true, maxlength: 20, autocomplete: "off", autocapitalize: "characters", spellcheck: "false", oninput: () => { begin.typed = box.value; } });
  box.value = begin.typed;
  return [head, h("p", {}, "After you pasted one of the texts below, your agent shows a code of eight letters. Type it here, once for each computer."),
    h("form", { class: "row", onsubmit: async (event) => {
      event.preventDefault();
      const asked = await send({ currentTarget: event.submitter }, "/api/join", { code: begin.typed });
      if (!asked) return box.select();
      $("news").hidden = true;
      Object.assign(begin, { asked, name: asked.computer ?? "" });
      redrawJoin(".who");
    } }, box, h("button", { type: "submit", class: "button main" }, "Go on"))];
}

function decidePart() {
  const { asked } = begin;
  const name = h("input", { "data-name": "computer", maxlength: 200, placeholder: "My laptop", oninput: () => { begin.name = name.value; } });
  name.value = begin.name;
  const decide = (way, done) => async (event) => {
    const called = begin.name.trim();
    const answer = await send(event, `/api/join/${way}`, { code: begin.typed, ...(way === "allow" && called ? { computer: called } : {}) });
    // After any other failure, such as a wrong name, the person can correct it.
    if (answer) Object.assign(begin, { asked: null, typed: "", name: "", done });
    else if (Date.parse(asked.ends_at) <= Date.now()) Object.assign(begin, { asked: null, typed: "" });
    else return;
    redrawJoin(answer ? ".joined" : "input");
  };
  return [h("p", { class: "who", tabindex: "-1" }, asked.computer ? ["A computer that calls itself “", h("bdi", {}, start(asked.computer, 200)), "” wants in."] : "A computer without a name wants in."),
    h("p", { class: "alert" }, h("strong", {}, "Is this your own agent, and did it show you this code just now? "), "If someone sent you the code, refuse it: they would get in with your name."),
    h("p", { class: "small" }, me.role === "read" ? "It could read everything here for 90 days." : "It could read everything here, make proposals and take tasks for 90 days. It can never approve anything."),
    field("What do you call this computer?", name, "So that you know it again in the list of your computers."),
    h("p", { class: "row" }, button("Let it in", decide("allow", "allowed"), { class: "button main" }), button("Refuse it", decide("refuse", "refused")))];
}

function timerPart() {
  const order = `order=$(FACTKEEP_AGENT=${agentName()} factkeep start next) && FACTKEEP_AGENT=${agentName()} claude -p "$order" --permission-mode acceptEdits --allowedTools "Bash(factkeep *)"`;
  const line = (about, words) => {
    const code = h("pre", { class: "paste", tabindex: "0" }, words);
    return [h("p", { class: "small" }, about), code, h("p", { class: "row" }, button("Copy", () => copy(words, code), { "aria-label": `Copy: ${about}` }))];
  };
  return [h("h2", {}, "Let an agent do waiting tasks by a timer"),
    line("In a Claude Code window that stays open:", "/loop 1h Run `factkeep start next` and do what it prints."),
    line("With cron, each hour:", `0 * * * * cd /path/to/project && ${order}`),
    line("In a CI job, with FACTKEEP_STORE and the key of an agent in FACTKEEP_KEY:", order),
    h("p", { class: "soft small" }, "If nothing waits, no agent starts. With cron, this agent must have logged in once on that computer.")];
}

function helpPart() {
  return h("details", { class: "act" }, h("summary", {}, "It does not work"),
    h("ul", { class: "plain-list" },
      h("li", {}, h("strong", {}, "The program factkeep is missing. "), "It is installed once on each computer. Ask the person who runs this server."),
      h("li", {}, h("strong", {}, "You see no code. "), "Say to your agent: “Show me the code that factkeep login printed.” If it shows none, your computer is in already."),
      h("li", {}, h("strong", {}, "The code is not taken. "), "It works for 10 minutes. Say to your agent: “Log in again.”"),
      h("li", {}, h("strong", {}, "The agent asks before it does something. "), "That is right: read what it wants before you allow it."),
      h("li", {}, h("strong", {}, "The agent has no network. "), "Codex, for example, has none in its usual setting. Allow it for this.")));
}
