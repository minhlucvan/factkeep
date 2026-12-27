// The first steps of a new space, on the page of the space: what is done, and what comes next. It uses the functions of
// `app.js`, `team.js` and `start.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

const firstSteps = (() => {

/** Whoever wants no more of it says so once in this browser. */
const HIDDEN = () => `steps hidden ${SPACE}`;
const isHidden = () => { try { return localStorage.getItem(HIDDEN()) !== null; } catch { return false; } };

/** What is stored says how far the space is. An older space, and someone who may not say yes, gets nothing. */
async function askSteps() {
  if (!decides || isHidden()) return null;
  try {
    const { is_new: isNew, folders = [] } = await post("/v1/team/beginning");
    if (!isNew) return null;
    const all = (await post("/v1/team/agents")).agents.filter((one) => one.stands !== "out" && (one.approved || one.waits));
    const admin = all.find((one) => one.agent === ADMIN);
    const agents = all.filter((one) => one.agent !== ADMIN);
    const own = agents.filter((one) => one.approved && one.seat.window);
    const isMet = agents.length > 0 && agents.every((one) => one.approved);
    const pages = folders.reduce((sum, one) => sum + one.pages, 0);
    const done = [!admin || Boolean(admin.heard_at) || folders.length > 0, folders.some((one) => one.approved), pages > 0, isMet, isMet && own.every((one) => one.heard_at)];
    if (done.every(Boolean)) return null;
    const text = done[0] ? null : (await post("/v1/start", { agent: ADMIN })).text;
    return { done, folders, agents, own, pages, text };
  } catch {
    // The page is there without them.
    return null;
  }
}

/** That an agent came in is no change of a page, so nobody tells it. As long as the steps are there, they are asked for again. */
const LOOK_AGAIN = 4000;

function card(steps) {
  const holder = h("div", {});
  const draw = () => holder.replaceChildren(...(steps ? [drawCard(steps)] : []));
  const again_ = async () => {
    if (!holder.isConnected) return;
    if (!document.hidden) {
      const now = await askSteps();
      if (JSON.stringify(now) !== JSON.stringify(steps)) {
        const back = whereAmI();
        steps = now;
        draw();
        back();
      }
    }
    if (steps) setTimeout(again_, LOOK_AGAIN);
  };
  draw();
  if (steps) setTimeout(again_, LOOK_AGAIN);
  return holder;
}

function drawCard(steps) {
  const { done, folders, agents, own, pages, text } = steps;
  const next = done.indexOf(false);
  const row = (at, name, about, ...more) => h("li", { class: done[at] ? "ok" : at === next ? "now" : null }, h("span", { class: "n", "aria-hidden": "true" }, done[at] ? "✓" : String(at + 1)),
    h("div", {}, h("h3", {}, name, done[at] && h("span", { class: "unseen" }, " (done)")), h("p", { class: "soft" }, about), (done[at] || at === next) && more));
  const waits = folders.find((one) => !one.approved);
  const helpers = agents.filter((one) => one.approved && !one.seat.window);
  const agentRows = (some, state) => some.length > 0 && h("ul", { class: "mates" }, some.map((one) => h("li", {},
    h("span", {}, h("strong", {}, link(agentPages.agentAddress(one.agent) ?? address(one.agent), called.inLink(one.agent))), " ", one.job && h("bdi", { class: "soft" }, one.job)), state(one))));
  return h("section", { class: "steps-card", "aria-label": "Set up the space" }, h("h2", {}, "Set up ", h("bdi", {}, me.workspace)), h("ol", { class: "steps-in" },
    row(0, "Start admin", done[0] ? "admin is in. It works in the folder of your project." : "admin came with the space. Open Claude Code in the folder of your project, and paste this. There is no key in it.", !done[0] && paste(text)),
    row(1, "Choose what comes in", done[1] ? "You said yes to what admin suggested." : waits ? "admin looked through your folder and suggests what comes in. Nothing has moved yet." : "admin looks through your folder and suggests what comes in.",
      !done[1] && waits && h("p", {}, h("a", { class: "button main", href: address(waits.key), onclick: follow }, "Read what comes in"))),
    row(2, "The pages come in", done[2] ? `${many(pages, "page").replace(/^\d+/, pages.toLocaleString("en-GB"))}. The folder stays where it is, and the two stay in step.` : "The folder stays where it is. From then on, a change on one side comes to the other."),
    row(3, "Meet your agents", agents.length ? "admin wrote a handbook for each agent that it found in your folder." : "admin writes a handbook for each agent that it finds in your folder.",
      agentRows(agents, (one) => one.approved ? h("span", { class: "soft small" }, "You said yes") : link(address(one.agent), "Read its handbook"))),
    row(4, "Start them", "Each of these works in a window of its own.",
      agentRows(own, (one) => one.heard_at ? h("span", { class: "soft small" }, "Started") : link(agentPages.agentAddress(one.agent), "Start it")),
      helpers.length > 0 && h("p", { class: "soft small" }, list(helpers.map((one) => called.who(one.agent))), ` ${helpers.length === 1 ? "needs" : "need"} no window: admin starts ${helpers.length === 1 ? "it" : "them"} when there is a question.`))),
    h("p", {}, button("Hide these steps", () => {
      try { localStorage.setItem(HIDDEN(), "1"); } catch { /* Then they come back with the next look. */ }
      document.querySelector(".steps-card").parentElement.remove();
      $("main").focus();
    }, { class: "plain small" })));
}

function paste(text) {
  const words = h("pre", { class: "paste", tabindex: "0", "aria-label": "The text for admin" }, text);
  return [words, h("p", { class: "row" }, button("Copy the text", () => copy(text, words), { class: "button main" }), link("/start", "Type the code that it shows"))];
}

/** Today says that something is left, and leads there. */
function reminder(steps) {
  if (!steps) return null;
  const done = steps.done.filter(Boolean).length;
  return h("p", { class: "steps-left" }, link(spacePages.pageAddress(), `Set up the space: ${done} of ${steps.done.length} steps are done`));
}

return { askSteps, card, reminder };
})();
