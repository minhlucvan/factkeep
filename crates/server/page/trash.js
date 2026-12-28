// What is in the trash, and the way back. It runs after `agents.js`, uses the functions of `app.js` and `team.js`, and
// keeps their rule: whatever anyone wrote only ever becomes text.
"use strict";

{

const PART_OF_TRASH = 50;
const state_ = { most: PART_OF_TRASH };
const askTrash = () => ask(`/api/trash?${new URLSearchParams({ most: state_.most })}`);

function drawTrash(view) {
  header();
  document.title = "Trash · Factkeep";
  const more = async (event) => {
    event.currentTarget.disabled = true;
    state_.most += PART_OF_TRASH;
    await open(false, () => $("main"));
  };
  $("main").replaceChildren(h("div", { class: "team trash" }, face(PLACE_LOOKS.trash), h("h1", {}, "Trash"),
    h("p", { class: "soft" }, "These pages are in no other list. Nothing is ever deleted, and all their versions stay."),
    view.pages.length ? h("ul", { class: "rows" }, view.pages.map(trashRow)) : h("p", { class: "empty" }, "The trash is empty."),
    view.total > view.pages.length && h("p", { class: "row" }, h("span", { class: "soft small" }, `${view.pages.length} of ${view.total.toLocaleString("en-GB")} are shown.`), button("Show more", more))));
}

const trashRow = (one) => h("li", {}, h("p", { class: "top" }, link(one.opens ? spacePages.pageAddress(one.key) : address(one.key), h("bdi", {}, one.title)),
  me.role !== "read" && button("Bring it back", async (event) => {
    const at = [...document.querySelectorAll(".trash li")].indexOf(event.currentTarget.closest("li"));
    if (!await send(event, "/api/trash/back", { key: one.key, saw: one.version })) return;
    say(`${plain(one.title)} is back.`);
    // The button is gone with its line, so the keyboard goes on with the next one.
    await open(false, () => {
      const left = [...document.querySelectorAll(".trash li button")];
      return left[Math.min(at, left.length - 1)] ?? $("main");
    });
  }, { "aria-label": `Bring back ${plain(one.title)}` })),
h("p", { class: "small soft" }, key(one.key), " moved here by ", called.who(one.by?.person ?? one.by?.agent), ", ", when(one.at)),
one.file && h("p", { class: "small soft" }, "It is also the file ", h("bdi", {}, one.file), " of a folder, which comes back there too."));

const place = host.place;
host.place = (path, query) => path === "/trash" ? { ask: askTrash, draw: drawTrash, fresh: () => again() } : place(path, query);

}
