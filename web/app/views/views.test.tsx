import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import examples from "./examples.json";
import type { Shown, ShownView } from "../../client/views.ts";
import { GoingContext, type Going } from "../using.tsx";
import { amountOf, lineOf, numberWords, scaleOf } from "./values.ts";
import { View } from "./view.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const drawn = (it: ShownView, more: object = {}) => renderToStaticMarkup(<GoingContext value={going}><View it={it} {...more} /></GoingContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/[ \u00a0]+/g, " ").trim();
const at = "2026-12-30T09:00:00Z";
const view = (...show: Shown[]): ShownView => ({ view: { key: "views/one", version: 1 }, title: "One", at, show });
const NUMBER = { name: "Stock", type: "number", unit: "g" } as const;

test("what the server gives as an example can be drawn", () => {
  const all = examples["answer of view.answer"] as ShownView[];
  expect(all.length).toBeGreaterThan(4);
  for (const one of all) expect(words(drawn(one)), one.title).toContain(one.title);
});

test("a number keeps its digits, and has the signs that people write", () => {
  expect(["0", "1234.50", "-1234567", "1e9", "x"].map(numberWords)).toEqual(["0", "1,234.50", "\u22121,234,567", "1e9", "x"]);
  expect(lineOf({ words: ["2026-12-30"] }, { type: "date" })).toBe("30\u00a0Dec\u00a02026");
  expect(lineOf({ words: ["2026-12"] }, { type: "date" })).toBe("Dec\u00a02026");
});

test("a value that is not there is no bar of nought", () => {
  expect([amountOf(undefined), amountOf({ why: "no" }), amountOf({ words: ["0"] })]).toEqual([undefined, undefined, 0]);
  const html = drawn(view({ look: "bars", columns: [{ name: "Name", type: "words" }, NUMBER], rows: [{ cells: [{ words: ["Kale"] }, { words: ["40"] }] }, { cells: [{ words: ["Leek"] }, { why: "Stock is missing" }] }] }));
  expect(html.match(/<i style/g)).toHaveLength(1);
  expect(html).toContain("Stock is missing");
});

test("a bar begins at nought, also beside amounts below it", () => {
  const scale = scaleOf([50, 100]);
  expect([scale(0), scale(50), scale(100)]).toEqual([0, 50, 100]);
  expect(scaleOf([-50, 150])(0)).toBe(25);
  expect(scaleOf([0, 0])(0)).toBe(0);
});

test("each bar is drawn from nought, whatever the amounts are", () => {
  const bars = (amounts: string[], mark?: string) => {
    const html = drawn(view({ look: "bars", columns: [{ name: "Name", type: "words" }, NUMBER], rows: amounts.map((one) => ({ cells: [{ words: [one] }, { words: [one] }] })), ...(mark && { mark: { words: [mark] } }) }));
    return [...html.matchAll(/<i[^>]*style="inset-inline-start:([\d.]+)%;width:([\d.]+)%"/g)].map(([, from, width]) => [Number(from), Number(width)]);
  };
  // Amounts that lie close together look so: 98 is almost as long as 100, and not a stump beside it.
  expect(bars(["100", "98"])).toEqual([[0, 100], [0, 98]]);
  expect(bars(["50"], "200")).toEqual([[0, 25]]);
  // What is below nought ends where the others begin.
  expect(bars(["150", "-50"])).toEqual([[25, 75], [0, 25]]);
});

test("a line has a gap where nobody knows a value", () => {
  const row = (day: string, stock?: string) => ({ cells: [{ words: [day] }, stock === undefined ? { why: "nothing known" } : { words: [stock] }] });
  const line = (...rows: ReturnType<typeof row>[]) => drawn(view({ look: "line", by: 0, columns: [{ name: "Day", type: "date" }, NUMBER], rows, notes: [{ words: "2 pages have a newer value that waits." }] }));
  const html = line(row("2026-10-31", "9"), row("2026-11-30", "8"), row("2026-12-10"), row("2026-12-20", "4"), row("2026-12-30", "5"));
  expect(/class="way" d="([^"]*)"/.exec(html)?.[1]?.match(/M/g)).toHaveLength(2);
  expect(words(html)).toContain("30 Dec 2026: 5 g");
  expect(words(html)).toContain("2 pages have a newer value that waits.");
  // Whoever cannot see it reads each value.
  expect(html).toContain("<table");
  expect(words(line(row("2026-12-30")))).toContain("Nothing here");
});

test("nothing of a view that is off is drawn, and its name leads to it", () => {
  const html = drawn({ ...view({ look: "text", text: "Hidden" }), is_off: true });
  expect(words(html)).toBe("One");
  expect(html).toContain('href="/pages/views/one"');
});

test("a view that misses something says so in its own place", () => {
  expect(words(drawn({ ...view(), problems: ["This needs Stock, which was taken off Variety."] }))).toBe("One This needs Stock, which was taken off Variety.");
});

test("a link that this reader may not open is only its words", () => {
  const html = drawn(view({ look: "table", columns: [{ name: "Name", type: "words" }, { name: "Supplier", type: "page" }], rows: [{ page: "varieties/leek", cells: [{ words: ["Leek"] }, { words: ["Oakrow"], leads: [null] }] }] }));
  expect(html).toContain("Oakrow");
  expect(html.match(/href="/g)).toHaveLength(2);
});

test("words of a page are never read as something else", () => {
  const html = drawn(view({ look: "text", text: "<img src=x>" }, { look: "list", columns: [{ name: "Name", type: "words" }], rows: [{ page: "a", cells: [{ words: ["<b>x</b>"] }] }] }));
  expect(html).not.toMatch(/<img|<b>x/);
});

test("what can be turned stands as words, and is a button only where somebody may turn it", () => {
  const it: ShownView = { ...view(), can_set: [{ name: "below", label: "Below", type: "number", unit: "g", now: 1000 }] };
  expect(words(drawn(it))).toBe("One Below 1,000 g");
  expect(drawn(it)).not.toContain("<button");
  expect(drawn(it, { onTurn: () => {} })).toContain("<button");
});

const FEW: Shown = { look: "list", columns: [{ name: "Name", type: "words" }], rows: [{ page: "a", cells: [{ words: ["Kale"] }] }], more: 2, notes: [{ words: "1 page has no Stock.", page: "varieties/bean" }, { words: "Some have two." }] };

test("what is left out can be pressed, and a note about one page leads to it", () => {
  const html = drawn(view(FEW), { onMore: () => {} });
  expect(html).toMatch(/<button[^>]*>and 2 more<\/button>/);
  expect(html).toMatch(/<a href="\/pages\/varieties\/bean"[^>]*>1 page has no Stock\.<\/a>/);
  expect(html).toContain("<span>Some have two.</span>");
  // Where nobody can ask for the rest, it does not look like a button.
  expect(drawn(view(FEW))).not.toContain("<button");
});

test("that a version waits stands below the title, and before what is shown", () => {
  const html = words(drawn({ ...view({ look: "text", text: "Inside" }), waits: { version: 2, by: "agents/buyer", at, reads: "" } }));
  expect(html).toBe("One buyer changed it, and that waits for a yes. Inside");
});

test("each page that a view names opens at the address of a page", () => {
  const rows = [{ page: "varieties/kale", group: 0, cells: [{ words: ["Kale"] }, { words: ["2026-12-30"] }, { words: ["5"] }] }];
  const columns = [{ name: "Name", type: "words" }, { name: "Day", type: "date" }, NUMBER] as const;
  for (const look of ["table", "board", "cards", "list", "bars"] as const) {
    expect(drawn(view({ look, columns: [...columns], rows, groups: ["New"] })), look).toContain('href="/pages/varieties/kale"');
  }
});

test("a view in a view has nothing to turn, and does not say that a version waits", () => {
  const inner: ShownView = { ...view({ look: "text", text: "Inside" }), title: "Two", can_set: [{ name: "below", label: "Below", type: "number", now: 5 }], waits: { version: 2, by: "agents/buyer", at, reads: "" } };
  expect(words(drawn(view({ look: "view", view: inner }), { onTurn: () => {} }))).toBe("One Two Inside");
});

test("only mine says Yours beside its title, and says when the view for all changed", () => {
  const it: ShownView = { ...view({ look: "text", text: "Inside" }), yours: true, has_mine: true, all_changed: "2026-12-03T09:00:00Z" };
  const html = drawn(it, { onAll: () => {}, onTake: () => {}, onKeep: () => {} });
  expect(words(html)).toContain("Yours");
  expect(words(html)).toContain("The view for all changed on 3 December 2026.");
  expect(words(html)).toContain("Look at the one for all");
  expect(html).toContain("Take it");
  expect(html).toContain("Keep mine");
  // What is not mine says no such thing, and the one for all offers mine when there is one.
  expect(words(drawn(view({ look: "text", text: "Inside" })))).not.toContain("Yours");
  expect(words(drawn({ ...view({ look: "text", text: "Inside" }), has_mine: true }, { onMine: () => {} }))).toContain("Look at mine");
});
