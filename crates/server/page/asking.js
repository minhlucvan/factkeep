// The questions under a page: a person asks an agent, reads its answer, and puts it into the page or makes work of it.
// It uses the functions of `app.js` and `team.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

const underPage = (() => {

/** What stands on the page now. The list is drawn anew when something changes, and the box for a question stays. */
const now = { view: null, list: null, count: null, open: null };

async function askFor(name) {
  const [under, all] = await Promise.all([post("/api/page/under", { page: name }), post("/v1/team/agents")]);
  // Whoever is there comes first, because a person mostly takes the first.
  const [there, away] = [false, true].map((quiet) => all.agents.filter((one) => one.stands !== "out" && one.quiet === quiet));
  const admin = there.find((one) => one.agent === ADMIN);
  // Whoever has no window of its own is as near as admin, which starts it.
  const helpers = new Set(all.agents.filter((one) => one.approved && !one.seat.window).map((one) => one.agent));
  const [near, far] = [away.filter((one) => admin && helpers.has(one.agent)), away.filter((one) => !admin || !helpers.has(one.agent))];
  return { ...under, helpers: [...helpers], admin: Boolean(admin), agents: [...there, ...near, ...far].map((one) => one.agent) };
}

function box(view) {
  const list = h("ul", { class: "questions" });
  const count = h("span", { class: "soft" });
  Object.assign(now, { view, list, count, open: null });
  drawList();
  return h("section", { class: "page under", "aria-label": "Questions" }, h("h2", {}, "Questions ", count), view.writes && askForm(view), list);
}

function askForm(view) {
  const { agents } = view.under;
  if (!agents.length) return h("p", { class: "soft" }, "No agent is here yet that could answer. ", link("/start", "Let one in"));
  const [slot, whom] = [`ask ${view.key}`, `whom ${view.key}`];
  const question = h("textarea", { "data-name": "question", "aria-label": "Your question", placeholder: "Ask an agent about this page", maxlength: 10000, rows: 2, oninput: () => drafts.set(slot, question.value) });
  question.value = drafts.get(slot) ?? "";
  const agent = h("select", { "data-name": "ask whom", "aria-label": "Who answers", onchange: () => drafts.set(whom, agent.value) }, choices(agents, drafts.get(whom)));
  return h("div", { class: "ask" }, question, h("div", { class: "row" }, agent, button("Ask", async (event) => {
    if (!question.value.trim()) {
      news("Write your question first.");
      return question.focus();
    }
    const asked = await send(event, "/v1/team/ask_page", { page: { key: view.key, version: view.version }, for: agent.value, question: question.value });
    if (!asked) return;
    drafts.delete(slot);
    question.value = "";
    say(`Your question waits for ${called.words(agent.value)}.`);
    await refresh();
    question.focus();
  }, { class: "button main" })));
}

const choices = (names, chosen) => names.map((name) => h("option", { value: name, selected: name === chosen }, called.words(name)));

function drawList() {
  const { questions, total } = now.view.under;
  now.count.textContent = total ? String(total) : "";
  now.list.replaceChildren(...questions.map(row));
  if (total > questions.length) now.list.append(h("li", { class: "soft small" }, `The newest ${questions.length} are shown.`));
}

function row(one) {
  const { view } = now;
  const about = one.about !== view.under.newest && h("span", {}, "about ", link(spacePages.pageAddress(view.key, one.about), `version ${one.about}`));
  const item = h("li", { class: "question-row", id: one.question, tabindex: "-1" },
    h("p", { class: "words asked" }, one.text),
    h("p", { class: "about soft small" }, called.who(one.asked_by), " asked ", called.who(one.for), when(one.asked_at), about),
    one.answer ? answer(one) : waiting(one),
    view.writes && acts(one));
  return item;
}

function answer(one) {
  const { by, at, rests_on: pages = [] } = one.answer;
  return h("div", { class: "answer" }, h("p", { class: "about small" }, h("strong", {}, called.who(by)), " answered", when(at)),
    spacePages.partsOf(one.doc, one.links),
    pages.length > 0 && h("p", { class: "soft small" }, "It rests on ", list(pages.map(({ key: name, version }) => [called.thing(name, spacePages.pageAddress(name, version)), `, version ${version}`]))),
    one.kept && h("p", { class: "small" }, `In the page since version ${one.kept}.`),
    one.work?.length > 0 && h("p", { class: "small" }, "Work that came of it: ", list(one.work.map((task) => taskLink(task, "look at it")))));
}

function waiting(one) {
  if (one.stage === "claimed") return h("p", { class: "small" }, stage("claimed", "Reads it now"));
  if (one.stage === "dropped") return h("p", { class: "small" }, stage("dropped", "Nobody answers it any more"));
  const { helpers, admin } = now.view.under;
  const isHelper = helpers.includes(one.for);
  const who = called.who(one.for);
  if (isHelper && admin) return h("p", { class: "small" }, stage("ready", "Waits for its answer"), " ", called.who(ADMIN), " will start ", who, ".");
  if (!one.quiet) return h("p", { class: "small" }, stage("ready", "Waits for its answer"));
  const text = h("div", {});
  return h("div", { class: "alert" }, h("p", {}, isHelper ? [called.who(ADMIN), " starts ", who, ", and admin is not here now. "] : [who, one.heard_at ? [" was last heard from ", when(one.heard_at), ". "] : " has never been heard from. "], "The question waits until then."),
    now.view.writes && button(isHelper ? "How to start admin" : "How to start it", async (event) => {
      const start_ = await send(event, "/v1/start", { agent: isHelper ? ADMIN : one.for });
      if (!start_) return;
      const words = h("pre", { class: "paste", tabindex: "0" }, start_.text);
      text.replaceChildren(h("p", {}, "Paste this into a new window of your program for agents:"), words, h("p", { class: "row" }, button("Copy the text", () => copy(start_.text, words))));
    }), text);
}

function acts(one) {
  const { view } = now;
  const is = { question: one.question, saw: one.version };
  const done = async (words) => {
    now.open = null;
    say(words);
    await refresh();
  };
  const part = h("div", {});
  const open_ = () => {
    now.open = one.question;
    part.replaceChildren(workForm(one, is, done, () => { now.open = null; part.replaceChildren(); }));
  };
  if (now.open === one.question) open_();
  return h("div", {}, h("div", { class: "row" },
    one.answer && !one.kept && button("Put it into the page", async (event) => {
      const kept = await send(event, "/api/page/keep", { key: view.key, page: view.version, ...is });
      if (!kept) return;
      say("The answer stands at the end of the page.");
      await open(false, () => $(one.question));
    }),
    one.answer && button("Make work of it", () => { open_(); part.querySelector("textarea").focus(); }),
    button("Take it away", async (event) => {
      if (await send(event, "/v1/team/close", is)) await done("The question no longer stands here. It stays in the history.");
    })), part);
}

function workForm(one, is, done, close) {
  const slot = (name) => `${name} ${one.question}`;
  const goal = draft(slot("goal"), { "data-name": "work goal", "aria-label": "What to do", rows: 3, maxlength: 10000, placeholder: "What should be done with this answer? The first line is the name of the work." });
  const agent = whoDoes(now.view.under.agents, drafts.get(slot("for")), { "data-name": "work for" });
  agent.addEventListener("change", () => drafts.set(slot("for"), agent.value));
  const yes = h("input", { type: "checkbox", "data-name": "work needs yes", onchange: () => drafts.set(slot("yes"), yes.checked) });
  yes.checked = drafts.get(slot("yes")) === true;
  return h("div", { class: "work-form" }, goal, h("p", { class: "row" }, h("label", { class: "who-does" }, h("span", {}, "Who does it "), agent)), seeFirst(yes),
    h("div", { class: "row" }, button("Give this work", async (event) => {
      if (!titleOf(goal.value)) {
        news("Say what to do, so that an agent knows when it is done.");
        return goal.focus();
      }
      const made = await send(event, "/v1/team/make_work", { ...is, ...(agent.value ? { for: agent.value } : {}), title: titleOf(goal.value), goal: goal.value, needs_yes: yes.checked });
      if (!made) return;
      ["goal", "for", "yes"].forEach((name) => drafts.delete(slot(name)));
      await done("The work is given.");
    }, { class: "button main" }), button("Cancel", close)));
}

/** Reads the list again. Whoever types in it goes on at the same place. */
async function refresh() {
  const { view } = now;
  const under = await askFor(view.key);
  if (now.view !== view || !now.list.isConnected || JSON.stringify(under) === JSON.stringify(view.under)) return;
  const back = whereAmI();
  view.under = under;
  drawList();
  back();
}

return { askFor, box, refresh };
})();
