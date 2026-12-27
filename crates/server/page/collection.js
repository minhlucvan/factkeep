// A folder of pages as a collection: five ways to look at it, and one value at a time. It uses the functions of
// `app.js`, `team.js` and `pages.js`, and keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

/** All scripts of the app share their names, so this one keeps its own to itself. */
const collection = (() => {

const LAYOUTS = { table: "Table", board: "Board", gallery: "Cards", list: "List", calendar: "Calendar" };
const TESTS = { is: "is", is_not: "is not", has: "has the words", over: "is more than", under: "is less than", filled: "has a value", empty: "is empty" };
const KINDS = { words: "Words", number: "Number", date: "Day", check: "Yes or no", choice: "One of a few", many: "Several", page: "Page" };
const NEEDS_NOTHING = ["filled", "empty"];
const count = (number) => number.toLocaleString("en");
const copy = (data) => structuredClone(data);

/** What is on the screen. A person can change their view without changing that of others. */
let look = null;

const viewAddress = (place, name) => `${spacePages.pageAddress(place)}${name ? `?${new URLSearchParams({ view: name })}` : ""}`;

/** Asks for what is below a place. What the person changed in the view stays, as long as it is the same one. */
async function askBelow(place, query) {
  const named = query.get("view");
  if (look?.place !== place || look.named !== named) look = { place, named, view: null, kinds: null, words: "", month: null, shown: new Map(), turn: 0, editing: false, late: false, asked: new Set() };
  await load(look);
  return look.got;
}

async function load(mine) {
  const turn = ++mine.turn;
  const asked = { in: mine.place, words: mine.words };
  if (mine.view) Object.assign(asked, { view: clean(mine.view), kinds: mine.kinds });
  else if (mine.named) asked.named = mine.named;
  if (mine.month) asked.month = mine.month;
  const got = await post("/api/collection", asked);
  // Whoever opened more of a group still wants to see it.
  await Promise.all(got.groups.map(async (group) => {
    const wanted = Math.min(mine.shown.get(group.name) ?? 0, group.count);
    while (group.rows.length < wanted) {
      const more = await post("/api/collection", { ...asked, more: { group: group.name, from: group.rows.length } });
      const rows = more.groups[0]?.rows ?? [];
      if (!rows.length) break;
      group.rows.push(...rows);
    }
  }));
  if (turn !== mine.turn) return false;
  // What others saved comes in, unless this person is changing the view.
  const isMine = mine.view && isChanged(mine);
  mine.got = got;
  if (!isMine && (!mine.view || isChanged(mine))) {
    Object.assign(mine, { view: copy(savedView(got, mine.named) ?? got.view), kinds: copy(got.kinds) });
    if (part("panel")) drawPanel();
  }
  return true;
}

const savedView = (got, name) => name === undefined ? null : name === null ? got.views[0] : got.views.find((view) => view.name === name);
const same = (one, two) => JSON.stringify(one) === JSON.stringify(two);
/** A new view has no name that anyone saved, and `undefined` says so. */
function isChanged(mine) {
  if (!mine.got) return true;
  const saved = savedView(mine.got, mine.named);
  return !saved || !same(clean(saved), clean(mine.view)) || !same(mine.got.kinds, mine.kinds);
}

/** Without what says nothing, so that two views can be compared. */
function clean({ name, layout, by, only, sort, hide }) {
  const asked = (only ?? []).filter((one) => one.field && (one.value || NEEDS_NOTHING.includes(one.test)));
  return { name, layout, ...(by ? { by } : {}), ...(asked.length ? { only: asked } : {}), ...(sort ? { sort } : {}), ...(hide?.length ? { hide } : {}) };
}

/** Asks again and draws what came. Nobody loses a field in which they type. */
async function refresh() {
  const mine = look;
  if (!mine?.got) return;
  try {
    if (!await load(mine) || mine !== look) return;
    drawTop();
    if (mine.editing) mine.late = true;
    else drawRows();
  } catch (error) {
    if (error.status !== 401) news(sentence(error.message));
  }
}

let typed = null;
function soon(change) {
  clearTimeout(typed);
  typed = setTimeout(() => { change(); refresh(); }, 150);
}

const part = (name) => document.querySelector(`.collection .${name}`);

// ---- The bar above the pages ----

function box() {
  const find = h("input", { type: "search", "data-name": "find in collection", placeholder: "Find in these pages", "aria-label": "Find in these pages", oninput: (event) => {
    const words = event.currentTarget.value;
    soon(() => { look.words = words; look.shown.clear(); });
  } });
  find.value = look.words;
  const element = h("section", { class: "collection", "aria-label": "Pages below" },
    h("nav", { class: "views", "aria-label": "Views" }),
    h("div", { class: "tools" }, find, h("p", { class: "soft small counted", role: "status" })),
    h("details", { class: "change-view" }, h("summary", {}, "Change the view"), h("div", { class: "panel" })),
    h("div", { class: "pages-of" }));
  // The parts look for themselves in the page, so they are drawn once the box is there.
  queueMicrotask(() => {
    if (!element.isConnected) return;
    drawTop();
    drawPanel();
    drawRows();
    if (look.got.problem) news(sentence(look.got.problem));
  });
  return element;
}

function drawTop() {
  const { got, place, named } = look;
  part("views").replaceChildren();
  add(part("views"), [
    ...got.views.map((view, at) => h("a", { href: viewAddress(place, at ? view.name : null), onclick: follow, "aria-current": view === savedView(got, named) ? "true" : null }, h("bdi", {}, view.name))),
    got.writes && button("New view", newView, { class: "plain" }),
  ]);
  part("counted").textContent = `${got.total < got.all ? `${count(got.total)} of ` : ""}${count(got.all)} ${got.all === 1 ? "page" : "pages"}${isChanged(look) ? " · Only you see this view so far" : ""}`;
  const save = part("save");
  if (save) save.hidden = !isChanged(look);
}

function newView() {
  look.view = { ...copy(look.view), name: "" };
  look.named = undefined;
  part("change-view").open = true;
  drawTop();
  drawPanel();
  document.querySelector('[data-name="view name"]').focus();
}

const select = (name, choices, value, change, label) => {
  const element = h("select", { "data-name": name, "aria-label": label ?? null, onchange: (event) => { change(event.currentTarget.value); changedView(); } },
    Object.entries(choices).map(([value, words]) => h("option", { value }, plain(words))));
  element.value = value;
  return element;
};

function changedView() {
  look.shown.clear();
  drawTop();
  refresh();
}

/** A board needs groups and a calendar needs days, so the first field that fits is taken. */
function takeLayout(layout) {
  const { view, got } = look;
  view.layout = layout;
  const kind = (name) => got.columns.find((one) => one.name === name)?.kind;
  const first = (...kinds) => got.columns.find((one) => kinds.includes(one.kind))?.name;
  if (layout === "calendar" && kind(view.by) !== "date") view.by = first("date");
  if (layout === "board" && !view.by) view.by = first("choice", "check") ?? got.columns.find((one) => one.values)?.name;
  drawPanel();
}

function drawPanel() {
  const { view, got, kinds } = look;
  const panel = part("panel");
  const pressed = panel.contains(document.activeElement) ? document.activeElement.dataset.name : null;
  const names = Object.fromEntries(got.columns.map(({ name }) => [name, fieldNames().words(name)]));
  const isCalendar = view.layout === "calendar";
  const days = Object.fromEntries(got.columns.filter(({ kind }) => kind === "date").map(({ name }) => [name, names[name]]));
  const name = h("input", { "data-name": "view name", maxlength: "100", autocomplete: "off", oninput: (event) => { view.name = event.currentTarget.value; drawTop(); } });
  name.value = view.name;
  view.only ??= [];
  panel.replaceChildren();
  add(panel, [
    got.writes && field("Name", name),
    h("div", { class: "row" },
      field("Shown as", select("layout", LAYOUTS, view.layout, takeLayout)),
      field(isCalendar ? "Day" : "Groups", select("groups", isCalendar ? { "": "Choose a day", ...days } : { "": "No groups", ...names }, view.by ?? "", (value) => { view.by = value || undefined; })),
      field("Order", select("order", { " key": "As in the list", "": "Title", ...names }, view.sort ? view.sort.field ?? "" : " key", (value) => {
        view.sort = value === " key" ? undefined : { ...(value ? { field: value } : {}), down: view.sort?.down ?? false };
      })),
      field("Direction", select("direction", { up: "Smallest first", down: "Largest first" }, view.sort?.down ? "down" : "up", (value) => {
        if (view.sort) view.sort.down = value === "down";
      }))),
    h("fieldset", {}, h("legend", {}, "Only pages where"), view.only.map((only, at) => condition(only, at, names)),
      button("Add a condition", () => {
        view.only.push({ field: got.columns[0]?.name ?? "", test: "is", value: "" });
        drawPanel();
        [...panel.querySelectorAll('[data-name="condition field"]')].at(-1).focus();
      })),
    got.columns.length > 0 && h("fieldset", { class: "columns" }, h("legend", {}, "Properties"), got.columns.map(({ name, kind, empty }) => h("div", { class: "row" },
      h("label", {}, h("input", { type: "checkbox", "data-name": `show ${name}`, checked: !view.hide?.includes(name) && (!empty || look.asked.has(name)), onchange: (event) => {
        if (event.currentTarget.checked) look.asked.add(name);
        else look.asked.delete(name);
        const others = (view.hide ?? []).filter((one) => one !== name);
        view.hide = event.currentTarget.checked || empty ? others : [...others, name];
        changedView();
      } }), h("bdi", { title: name }, names[name]), empty && h("span", { class: "soft small" }, " empty")),
      select(`kind ${name}`, KINDS, kind, (value) => { hold(kinds, name, value); }, `What ${plain(names[name])} holds`)))),
    h("p", { class: "row save" },
      got.writes && button("Save for everybody", save, { class: "button main" }),
      button("Undo the changes", undo)),
    got.writes && got.views.length > 1 && look.named !== undefined && button("Remove this view", remove, { class: "plain" }),
  ]);
  part("save").hidden = !isChanged(look);
  if (pressed) [...panel.querySelectorAll("[data-name]")].find((it) => it.dataset.name === pressed)?.focus();
}

function condition(only, at, names) {
  const value = h("input", { "data-name": "condition value", "aria-label": "Value", autocomplete: "off", oninput: (event) => {
    const words = event.currentTarget.value;
    soon(() => { only.value = words; drawTop(); });
  } });
  value.value = only.value ?? "";
  value.hidden = NEEDS_NOTHING.includes(only.test);
  return h("div", { class: "row condition" },
    select("condition field", names, only.field, (name) => { only.field = name; }, "Property"),
    select("condition test", TESTS, only.test, (test) => { only.test = test; value.hidden = NEEDS_NOTHING.includes(test); }, "Condition"),
    value,
    button("Remove", () => { look.view.only.splice(at, 1); drawPanel(); changedView(); }, { "aria-label": `Remove condition ${at + 1}` }));
}

function undo() {
  if (look.named === undefined) look.named = new URLSearchParams(location.search).get("view");
  Object.assign(look, { view: copy(savedView(look.got, look.named) ?? look.got.views[0]), kinds: copy(look.got.kinds) });
  drawPanel();
  changedView();
}

/** Keeps the views of this collection for everybody. If someone else was faster, the person sees that and tries again. */
async function keep(views, kinds) {
  try {
    const { saw } = await post("/api/collection/save", { in: look.place, saw: look.got.saw, views: { kinds, views } });
    Object.assign(look.got, { saw, views, kinds: copy(kinds) });
    return true;
  } catch (error) {
    if (error.status === 409) await refresh();
    if (error.status !== 401) news(sentence(error.message));
    return false;
  }
}

async function save(event) {
  const pressed = event.currentTarget;
  const mine = look;
  pressed.disabled = true;
  const view = clean({ ...mine.view, name: mine.view.name.trim() });
  const at = mine.got.views.indexOf(savedView(mine.got, mine.named));
  const views = at < 0 ? [...mine.got.views, view] : mine.got.views.with(at, view);
  const kept = await keep(views, mine.kinds);
  pressed.disabled = false;
  if (!kept || mine !== look) return;
  goToView(at === 0 ? null : view.name, view);
}

function goToView(name, view) {
  Object.assign(look, { named: name, view: copy(view) });
  history.replaceState(null, "", inside(viewAddress(look.place, name)));
  state.shown = location.href;
  drawTop();
  drawPanel();
  refresh();
}

async function remove() {
  const { got, kinds } = look;
  const before = got.views;
  const views = before.filter((view) => view !== savedView(got, look.named));
  if (!await keep(views, got.kinds)) return;
  goToView(null, views[0]);
  news("The view is removed for everybody.", "Bring it back", async () => {
    if (await keep(before, kinds)) refresh();
  });
}

// ---- The pages ----

function drawRows() {
  const { got, view } = look;
  const place = part("pages-of");
  const active = document.activeElement;
  const pressed = place.contains(active) ? [active.closest("[data-key]")?.dataset.key, active.dataset.name] : null;
  place.replaceChildren();
  add(place, got.view.layout === "calendar" ? calendar() : got.groups.map(group));
  const empty = got.view.layout === "table" && got.total ? emptyColumns().map(({ name }) => name) : [];
  if (empty.length) place.append(h("p", { class: "soft small empty-columns" }, `${many(empty.length, "property is", "properties are")} empty on every page. `, button(`Show ${empty.map((name) => plain(fieldNames().words(name))).join(", ")}`, () => {
    for (const name of empty) look.asked.add(name);
    drawPanel();
    drawRows();
    part("wide").focus();
  }, { class: "plain", "data-name": "show empty" })));
  if (got.many > got.groups.length) place.append(h("p", { class: "soft" }, `These are the first ${got.groups.length} of ${count(got.many)} groups.`));
  if (!got.total) place.append(h("p", { class: "soft" }, got.all ? "No page fits. Change the words or the conditions." : "There are no pages here."));
  place.dataset.layout = got.view.layout;
  if (pressed?.[1]) {
    const row = [...place.querySelectorAll("[data-key]")].find((it) => it.dataset.key === pressed[0]) ?? place;
    [...row.querySelectorAll("[data-name]")].find((it) => it.dataset.name === pressed[1])?.focus({ preventScroll: true });
  }
}

/** People name the properties. Every object of a script already knows some names, such as `constructor`. */
const held = (all, name) => Object.hasOwn(all, name) ? all[name] : null;
const hold = (all, name, value) => Object.defineProperty(all, name, { value, enumerable: true, configurable: true, writable: true });
const fieldNames = () => called.fields(look.got.columns.map(({ name }) => name));
/** Whether a value of this column is a choice that several pages have. */
const isChoice = (kind) => kind === "choice" || kind === "many";
const columnOf = (name) => look.got.columns.find((one) => one.name === name);
const shownColumns = () => look.got.columns.filter(({ name, empty }) => !look.got.view.hide?.includes(name) && (!empty || look.asked.has(name)));
/** Columns that no page fills. They are there for whoever asks, and only for them. */
const emptyColumns = () => look.got.columns.filter(({ name, empty }) => empty && !look.got.view.hide?.includes(name) && !look.asked.has(name));

/** A value in words. A link to a page is shown by its name. */
function said(value, kind) {
  if (value === null || value === undefined) return "";
  if (Array.isArray(value)) return value.join(", ");
  if (typeof value === "object") return value.as_is;
  if (kind === "check") return held({ true: "Yes", false: "No" }, value) ?? value;
  if (kind === "page") return value.replace(/^\[\[(.*)\]\]$/, "$1").split("/").at(-1);
  return value;
}

function group(one) {
  const { got } = look;
  const { layout, by } = got.view;
  const rows = layout === "table" ? table(one.rows) : h("ul", { class: { board: "cards", gallery: "cards", list: "lines" }[layout] ?? "lines" }, one.rows.map(card));
  const more = one.rows.length < one.count && button("Show more", async (event) => {
    event.currentTarget.disabled = true;
    look.shown.set(one.name, one.rows.length + 1);
    await refresh();
  }, { "data-name": `more ${one.name ?? ""}` });
  const isGrouped = got.groups.length > 1 || one.name !== null;
  if (!isGrouped) return h("div", {}, rows, more);
  if (!one.count && (one.name === null || layout !== "board") && layout !== "board") return null;
  const title = one.name === null ? `No ${fieldNames().within(by)}` : said(one.name, columnOf(by)?.kind);
  const element = h("section", { class: "group" }, h("h3", {}, one.name !== null && isChoice(columnOf(by)?.kind) ? toned(title) : h("bdi", {}, title), " ", h("span", { class: "soft small" }, count(one.count))), rows, more);
  if (layout === "board" && canMove()) {
    element.addEventListener("dragover", (event) => { if (look.dragged) event.preventDefault(); });
    element.addEventListener("drop", (event) => {
      event.preventDefault();
      if (look.dragged) move(look.dragged.key, look.dragged.from, one.name);
      look.dragged = null;
    });
    for (const [at, item] of [...rows.children].entries()) {
      item.draggable = true;
      item.addEventListener("dragstart", (event) => {
        event.dataTransfer.setData("text/plain", one.rows[at].key);
        look.dragged = { key: one.rows[at].key, from: one.name };
      });
      item.addEventListener("dragend", () => { look.dragged = null; });
      item.append(moveTo(one.rows[at], one.name));
    }
  }
  return element;
}

/** A page with several values stands in several groups, so moving it would say too little. */
const canMove = () => look.got.writes && columnOf(look.got.view.by)?.kind !== "many";

function moveTo(row, from) {
  const { got } = look;
  const { by } = got.view;
  // Two groups can have names that look alike, so a place in the list says which one it is.
  const element = h("select", { "data-name": "move", "aria-label": `Move ${plain(row.title)} to`, onchange: (event) => move(row.key, from, got.groups[event.currentTarget.value].name) },
    got.groups.map(({ name }, at) => h("option", { value: at, selected: name === from }, name === null ? plain(`No ${fieldNames().within(by)}`) : plain(said(name, columnOf(by)?.kind)))));
  return element;
}

async function move(key, from, to) {
  if (from === to) return;
  try {
    await post("/api/page/field", { key, name: look.got.view.by, was: from, now: to });
  } catch (error) {
    if (error.status !== 401) news(sentence(error.message));
  }
  await refresh();
}

/** Who approved a page, and whether it still is as they approved it. */
function checked(yes) {
  if (!yes) return null;
  const who = called.who(yes.by);
  return yes.look ? h("span", { class: "checked moved" }, "Changed since ", who, " approved it", yes.no_yes && ", and the newest version has no yes") : h("span", { class: "checked" }, "Checked by ", who, ", ", when(yes.at));
}

function title(row) {
  const { place } = look;
  const path = row.key.slice(place ? place.length + 1 : 0);
  return h("span", { class: "titled" }, h("a", { class: "go", href: row.opens ? spacePages.pageAddress(row.key) : address(row.key), onclick: follow }, h("bdi", {}, row.title)),
    // A page deeper down says where it lies.
    path.includes("/") && h("span", { class: "soft small" }, h("bdi", {}, path.slice(0, path.lastIndexOf("/")))),
    checked(row.checked));
}

function card(row) {
  const { by } = look.got.view;
  const names = fieldNames();
  const values = shownColumns().filter(({ name }) => name !== by && said(held(row.fields, name), null)).map(({ name, kind }) => h("span", {}, h("span", { class: "soft" }, h("bdi", { title: name }, names.words(name)), " "), drawn(held(row.fields, name), kind)));
  return h("li", { "data-key": row.key }, title(row), values.length > 0 && h("p", { class: "small values" }, values));
}

function table(rows) {
  const [columns, names] = [shownColumns(), fieldNames()];
  return spacePages.wide(h("table", {},
    h("thead", {}, h("tr", {}, h("th", { scope: "col" }, "Page"), columns.map(({ name }) => h("th", { scope: "col" }, names.draw(name))))),
    h("tbody", {}, rows.map((row) => h("tr", { "data-key": row.key }, h("th", { scope: "row" }, title(row)),
      columns.map((column) => h("td", { class: { number: "to-right", date: "short" }[column.kind] ?? null }, valueIn(row, column))))))));
}

/** A value as it stands in a list. Of several choices each has its own color. */
function drawn(value, kind) {
  if (!isChoice(kind) || value === null || (typeof value === "object" && !Array.isArray(value))) return h("bdi", {}, said(value, kind));
  return h("span", { class: "several" }, [value].flat().map((word) => h("span", {}, toned(word))));
}

function valueIn(row, column) {
  const value = held(row.fields, column.name);
  const words = said(value, column.kind);
  const isAsIs = value !== null && typeof value === "object" && !Array.isArray(value);
  if (!look.got.writes || !row.opens || isAsIs) return h("span", { class: isAsIs ? "as-is" : null, title: isAsIs ? "Change this in the text of the page" : null }, drawn(value, column.kind));
  const element = h("button", { type: "button", class: "held", "data-name": column.name, "aria-label": `${plain(fieldNames().words(column.name))}: ${plain(words) || "empty"}`, onclick: () => {
    if (column.kind === "check" && (value === null || value === "true" || value === "false")) put(row, column, value, value === "true" ? "false" : "true").catch(told);
    else edit(row, column, value, element);
  } }, drawn(value, column.kind));
  return element;
}

const told = (error) => { if (error.status !== 401) news(sentence(error.message)); };

async function put(row, column, was, now) {
  await post("/api/page/field", { key: row.key, name: column.name, was, now });
  await refresh();
}

/** A field in the place of the value. Enter or leaving it saves, and Escape leaves it as it was. */
function edit(row, column, value, shown) {
  const several = Array.isArray(value) || column.kind === "many";
  const isDay = column.kind === "date" && (value === null || /^\d{4}-\d\d-\d\d$/.test(value));
  const element = h(several ? "textarea" : "input", { "aria-label": `${plain(fieldNames().words(column.name))}${several ? ", one in each line" : ""}`, autocomplete: "off" });
  if (isDay) element.type = "date";
  if (column.kind === "number") element.inputMode = "decimal";
  element.value = several ? [value ?? []].flat().join("\n") : value ?? "";
  const before = element.value;
  let was = value;
  let busy = false;
  let offers = null;
  if (!several && column.values?.length) {
    offers = h("datalist", { id: "offers" }, column.values.map((value) => h("option", { value })));
    element.setAttribute("list", "offers");
  }
  const close = (back) => {
    busy = true;
    look.editing = false;
    offers?.remove();
    element.replaceWith(shown);
    if (back) shown.focus({ preventScroll: true });
    if (look.late) {
      look.late = false;
      refresh();
    }
  };
  const save = async (back) => {
    if (busy) return;
    if (element.value === before && was === value) return close(back);
    const lines = element.value.split("\n").map((line) => line.trim()).filter(Boolean);
    const now = several ? (lines.length ? lines : null) : element.value || null;
    busy = true;
    try {
      const { fields } = await post("/api/page/field", { key: row.key, name: column.name, was, now });
      hold(row.fields, column.name, held(fields, column.name));
      look.late = true;
      shown.replaceChildren(h("bdi", {}, said(now, column.kind)));
      close(back);
    } catch (error) {
      busy = false;
      // What was typed stays. Saving once more puts it over what the other person wrote, and now they know it.
      if (error.status === 409) {
        was = error.more.now;
        news(`Someone else wrote “${plain(said(was, column.kind)) || "nothing"}” here. Save again to put yours in its place, or press Escape.`);
        element.focus();
      } else told(error);
    }
  };
  element.addEventListener("keydown", (event) => {
    if (event.key === "Escape") close(true);
    else if (event.key === "Enter" && (!several || event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      save(true);
    }
  });
  element.addEventListener("blur", () => save(false));
  look.editing = true;
  shown.replaceWith(element);
  if (offers) element.after(offers);
  element.focus();
  if (!isDay) element.select();
}

// ---- A month ----

const WEEK = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const monthName = new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric", timeZone: "UTC" });

function calendar() {
  const { got } = look;
  const { by } = got.view;
  if (!by || columnOf(by)?.kind !== "date") return [h("p", { class: "soft" }, "A calendar needs a property that holds days. Choose one under “Change the view”.")];
  const month = got.month ?? new Date().toISOString().slice(0, 7);
  const [year, number] = month.split("-").map(Number);
  const first = new Date(Date.UTC(year, number - 1, 1));
  const step = (by) => () => {
    look.month = new Date(Date.UTC(year, number - 1 + by, 1)).toISOString().slice(0, 7);
    look.shown.clear();
    refresh();
  };
  // A value can also hold an hour, so one day can have several groups.
  const on = (day) => got.groups.filter(({ name }) => name?.slice(0, 10) === day);
  const last = new Date(Date.UTC(year, number, 0)).getUTCDate();
  const before = (first.getUTCDay() + 6) % 7;
  const days = Array.from({ length: last }, (_, at) => {
    const found = on(`${month}-${String(at + 1).padStart(2, "0")}`);
    const rows = found.flatMap((one) => one.rows);
    const all = found.reduce((sum, one) => sum + one.count, 0);
    return h("li", { class: `day${rows.length ? "" : " none"}` }, h("span", { class: "soft small" }, `${at + 1} `, h("span", { class: "week-day" }, WEEK[(before + at) % 7])),
      rows.length > 0 && h("ul", {}, rows.map(card)), all > rows.length && h("p", { class: "soft small" }, `and ${count(all - rows.length)} more`));
  });
  const without = got.groups.find(({ name }) => name === null);
  return [
    h("div", { class: "row month" }, button("Earlier", step(-1), { "data-name": "earlier" }), h("h3", { role: "status" }, monthName.format(first)), button("Later", step(1), { "data-name": "later" })),
    h("ol", { class: "days" }, WEEK.map((name) => h("li", { class: "week soft small", "aria-hidden": "true" }, name.slice(0, 3))), Array.from({ length: before }, () => h("li", { class: "before", "aria-hidden": "true" })), days),
    without?.count ? group(without) : null,
  ];
}

return { askBelow, box, refresh };
})();
