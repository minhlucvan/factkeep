// The spaces of a person, and who is in one. It uses the functions of `app.js` and `team.js`, and keeps their rule:
// whatever anyone wrote only ever becomes text.
"use strict";

/** All scripts of the app share their names, so this one keeps its own to itself. */
const people = (() => {

/** What a role is called in the app. The server says `read`, `work`, `approve` and `manage`. */
const MAY = { read: "sees", work: "writes", approve: "says yes", manage: "looks after it" };
const isAgent = (name) => name.startsWith("agents/");

/** The spaces that this browser is signed in to, and a new key until its person has it. */
const known = { spaces: null, made: null };

// ---- The choice of a space ----

/** The name of the space, and behind it what a person seldom goes to: who they are, the other places and spaces. It is
    made once and stays, so that a person can type while the page is drawn anew. */
function chooser(seldom) {
  const list = h("div", { class: "spaces" });
  const box = h("details", { class: "space", onkeydown: closeWithEscape }, h("summary", { title: "Your account, and other places and spaces" }, glyph(PLACE_LOOKS.space), h("bdi", { class: "name" }, me.workspace)), h("div", { class: "menu" },
    h("p", { class: "me" }, h("span", {}, called.who(me.name, false), " in ", h("bdi", {}, me.workspace)), h("button", { type: "button", class: "plain", onclick: signOut }, "Sign out")),
    seldom, h("h3", {}, "Spaces"), list));
  const load = async () => {
    known.spaces = (await ask("/v1/spaces")).spaces;
    draw();
  };
  const draw = () => {
    const here = known.spaces?.find((space) => SPACE ? SPACE === `/s/${space.address}` : known.spaces.length === 1);
    list.replaceChildren();
    add(list, [
      h("ul", {}, (known.spaces ?? []).map((space) => h("li", {},
        // Another space is another page: nothing of this one may stay in memory.
        h("a", { href: `/s/${space.address}/pages`, "aria-current": space === here ? "true" : null }, h("bdi", {}, space.name)),
        h("span", { class: "soft small" }, `${MAY[space.role] ?? space.role}`)))),
      known.made ? newKey(draw) : manages && makeForm(load),
      h("p", { class: "small" }, h("a", { href: "/sign-in" }, "Add a space with a key")),
    ]);
  };
  box.addEventListener("toggle", () => { if (box.open) load().catch((error) => news(sentence(error.message))); });
  return box;
}

function makeForm(load) {
  const name = h("input", { "data-name": "space name", required: true, maxlength: "100", autocomplete: "off" });
  return h("form", { onsubmit: async (event) => {
    event.preventDefault();
    const made = await send({ currentTarget: event.target.querySelector("[type=submit]") }, "/v1/spaces", { name: name.value.trim() });
    if (!made) return;
    known.made = made;
    try {
      await load();
      // With two spaces an address must say which one it means, also those that are on this page already.
      const before = SPACE || known.spaces.find((space) => space.address !== made.address);
      if (!SPACE && before) {
        const here = pathHere() + location.search + location.hash;
        SPACE = `/s/${before.address}`;
        history.replaceState(null, "", inside(here));
        await open(false);
        await load();
      }
    } catch (error) {
      news(sentence(error.message));
    }
    document.querySelector(".space .secret")?.focus();
  } }, field("A new space", name), h("button", { type: "submit", class: "button" }, "Make the space"));
}

function newKey(draw) {
  const box = h("input", { class: "code", readonly: true, "aria-label": "Your key", onfocus: () => box.select() });
  box.value = known.made.secret;
  return h("section", { class: "secret", tabindex: "-1", "aria-label": "Your key" },
    h("p", {}, "This is your key for ", h("bdi", {}, known.made.name), ". Keep it in your password manager. Nobody can see it again, also not here."), box,
    h("p", { class: "row" }, button("Copy the key", async () => {
      try {
        await navigator.clipboard.writeText(box.value);
        news("The key is copied.");
      } catch {
        box.focus();
        news("The browser did not allow it. The key is selected: copy it yourself.");
      }
    }), button("I have it", () => {
      known.made = null;
      box.value = "";
      draw();
      document.querySelector(".space > summary").focus();
    })));
}

// ---- Who is here ----

/** An agent with a handbook belongs here before it has a login: someone must read it, and then start it. */
async function askPeople() {
  const [{ members }, { agents }, { agents: at_work }] = await Promise.all([post("/v1/members"), post("/v1/team/agents"), ask("/api/agents")]);
  const known = new Set(members.map((one) => one.name));
  const lines = new Map(agents.map((line) => [line.agent, line]));
  const works = new Map(at_work.map((one) => [one.key, one]));
  const coming = agents.filter(({ agent, approved, waits }) => !known.has(agent) && (approved || waits)).map(({ agent }) => ({ name: agent }));
  const all = [...members, ...coming].map((one) => ({ ...one, line: lines.get(one.name), works: works.get(one.name) }));
  return { members: all.sort((one, two) => (one.name < two.name ? -1 : 1)), hasAdmin: lines.get(ADMIN)?.quiet === false };
}

function drawPeople({ members, hasAdmin }) {
  header();
  document.title = "People · Factkeep";
  const part = (name, items) => items.length > 0 && h("section", { "aria-label": name }, h("h2", {}, name), h("ul", { class: "rows people" }, items.map((one) => row(one, hasAdmin))));
  $("main").replaceChildren(h("div", { class: "team wide-page" }, face(PLACE_LOOKS.people), h("h1", {}, "People and agents"),
    h("p", { class: "soft" }, "Everyone in ", h("bdi", {}, me.workspace), ", what they may do here, and what they do now."),
    part("People", members.filter((one) => !isAgent(one.name))), part("Agents", members.filter((one) => isAgent(one.name))),
    manages && h("p", { class: "small" }, "To let someone in, ", link("/agents", "make a key for them"), ".")));
}

function row({ name, role, line, works }, hasAdmin) {
  if (!isAgent(name)) return h("li", {}, h("span", { class: "who-is" }, h("strong", {}, called.who(name, false)), name === me.name && h("span", { class: "soft" }, ", you")), h("span", { class: "may" }, manages ? choice(name, role) : MAY[role] ?? role), h("span", { class: "is" }));
  return h("li", {}, h("span", { class: "who-is" }, h("strong", {}, link(agentPages.agentAddress(name) ?? address(name), called.inLink(name))), line?.job && h("bdi", { class: "job soft small" }, line.job)),
    // What an agent may do stands in its handbook, and a person approves that. A key can only take from it.
    h("span", { class: "may" }, role === "read" || line?.seat.place === "sees" ? MAY.read : MAY.work), h("span", { class: "is" }, standing(line, works, hasAdmin)));
}

const MOST_LABELS = 8;

/** Who is in the space, each as a small label with what they may do. The people stand first. */
function labels(members) {
  const all = [...members].sort((one, two) => isAgent(one.name) - isAgent(two.name)).slice(0, MOST_LABELS);
  return h("ul", { class: "members", "aria-label": "Who is here" }, all.map(({ name, role, line }) => {
    const may = isAgent(name) ? (role === "read" || line?.seat.place === "sees" ? MAY.read : MAY.work) : (MAY[role] ?? role).replace(" it", "");
    const inside_ = [icon(isAgent(name) ? "agent" : "person"), h("bdi", {}, called.words(name, false).replace(" (agent)", "")), isAgent(name) && h("span", { class: "unseen" }, " (agent)"), h("span", { class: "soft" }, ` ${may}`)];
    return h("li", {}, isAgent(name) ? h("a", { class: "is-agent", href: agentPages.agentAddress(name) ?? address(name), onclick: follow }, inside_) : h("a", { href: inside(`/journal?${new URLSearchParams({ by: name })}`), title: "What they did", onclick: follow }, inside_));
  }), h("li", {}, link("/people", members.length > all.length ? `All ${members.length}` : "Members")));
}

/** How an agent stands now, and what it works on. */
function standing(line, works, hasAdmin) {
  if (line?.stands === "out") return stage("dropped", "Let go");
  const [work] = works?.works ?? [];
  if (work) return h("span", { class: "state working" }, "Works on ", taskLink(work.task, work.title), works.works_total > 1 && ` and ${works.works_total - 1} more`);
  if (line?.waits && !line.approved) return stage("waiting", "Waits for a yes");
  if (line?.trial) return stage("ready", `On trial, ${line.trial.good} of ${line.trial.results} good`);
  if (line?.approved && !line.seat.window) return hasAdmin ? stage("done", "admin starts it when needed") : stage("blocked", "Waits for admin");
  if (!line?.heard_at) return stage("blocked", "Not started yet");
  if (line.quiet) return h("span", { class: "state quiet" }, "Away since ", ago(line.heard_at));
  // It asks at least every 100 seconds, and the server writes that down once a minute. After more nobody can know.
  return Date.now() - Date.parse(line.heard_at) > 3 * 60_000 ? h("span", { class: "state quiet" }, "Last here ", ago(line.heard_at)) : stage("done", "Here, nothing to do");
}

function choice(name, role) {
  const pressed = h("span", {});
  const box = h("select", { "aria-label": `What ${plain(name)} may do`, onchange: () => {
    // One wrong key on the keyboard changes a choice. So the right itself only changes with a second press.
    pressed.replaceChildren(...(box.value === role ? [] : [button("Change", (event) => change(event, name, box, role), { "data-name": `change ${name}` })]));
  } }, Object.entries(MAY).map(([value, words]) => h("option", { value, selected: value === role }, words)));
  return h("span", { class: "choice" }, box, pressed);
}

async function change(event, name, box, before) {
  const role = box.value;
  try {
    event.currentTarget.disabled = true;
    await post("/v1/members/role", { name, role });
  } catch (error) {
    await again().catch(() => { box.value = before; });
    if (error.status !== 401) news(sentence(error.message));
    return;
  }
  // The whole page was drawn for the old right.
  if (name === me.name) return location.reload();
  await again();
  news(`${called.words(name)} now ${MAY[role]}.`);
}

/** Who works and on what changes all the time. A choice that someone has yet to confirm stays as it is. */
const fresh = async () => { if (!document.querySelector(".people .choice button")) await again(); };

return { labels, chooser, askPeople, drawPeople, fresh };
})();
