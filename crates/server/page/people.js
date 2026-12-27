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

/** Stands above the list of pages. It is made once and stays, so that a person can type while the page is drawn anew. */
function chooser() {
  const list = h("div", { class: "spaces" });
  const box = h("details", { class: "space" }, h("summary", {}, h("bdi", {}, me.workspace)), list);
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
  const [{ members }, { agents }] = await Promise.all([post("/v1/members"), post("/v1/team/agents")]);
  const known = new Set(members.map((one) => one.name));
  const coming = agents.filter(({ agent, approved, waits }) => !known.has(agent) && (approved || waits))
    .map(({ agent, approved, stands }) => ({ name: agent, stands, may: approved ? "approved, and not started yet" : "waits for a yes" }));
  return { members: [...members, ...coming].sort((one, two) => (one.name < two.name ? -1 : 1)) };
}

function drawPeople({ members }) {
  header();
  document.title = "People · Factkeep";
  $("main").replaceChildren(h("div", { class: "team" }, h("h1", {}, "People and agents"),
    h("p", { class: "soft" }, "Everyone in ", h("bdi", {}, me.workspace), " and what they may do here."),
    h("ul", { class: "rows people" }, members.map(row)),
    manages && h("p", {}, "To let someone in, ", link("/agents", "make a key for them"), ".")));
}

function row({ name, role, stands, may }) {
  const words = isAgent(name) ? ["agent", standing(stands)] : [name === me.name && "you"];
  return h("li", {}, h("span", { class: "who-is" }, isAgent(name) ? link(agentPages.agentAddress(name) ?? address(name), h("bdi", {}, name)) : h("bdi", {}, name), h("span", { class: "soft small" }, words.filter(Boolean).join(", "))),
    // What an agent may do stands in its handbook, and a person approves that.
    manages && !isAgent(name) ? choice(name, role) : h("span", {}, may ?? MAY[role] ?? role));
}

function standing(stands) {
  if (stands?.trial) return `on trial for ${many(stands.trial.results, "result")}`;
  return stands === "out" ? "let go" : null;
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
  news(`${name} now ${MAY[role]}.`);
}

return { chooser, askPeople, drawPeople };
})();
