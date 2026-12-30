import { expect, test } from "vitest";

import type { JournalEntry } from "../../client/shapes.ts";
import { byDay, rowsOf } from "./entries.ts";

const at = (day: number, hour: number) => new Date(2026, 1, day, hour).toISOString();
const entry = (own: Partial<JournalEntry>): JournalEntry => ({ at: at(6, 9), by: "agents/writer", act: "did", title: "May", ...own });
const page = (key: string, version = 1) => ({ key, version });
const from = (day: number, ...pages: JournalEntry["pages"] & {}) => entry({ at: at(day, 9), by: "agents/keeper", folder: "sys/folders/shop", title: pages[0]?.key ?? "", pages });
const words = (all: JournalEntry[], isAll = true) => rowsOf(all, "people/ana", isAll).map(({ sentence }) => sentence.map((part) => (typeof part === "string" ? part : part.own)).join(""));

test("each act is a sentence", () => {
  const one = [page("reports/may")];
  const said: [Partial<JournalEntry>, string][] = [
    [{ pages: one }, "writer wrote May"],
    [{ pages: [page("reports/may", 2)] }, "writer changed May"],
    [{ pages: one, trashed: true }, "writer moved May to the trash"],
    [{ pages: one, asks: "trash" }, "writer asked to put May into the trash"],
    [{ pages: one, asks: "back" }, "writer asked to bring May back from the trash"],
    [{ pages: one, judged: "approved", trashed: true }, "writer said yes to the trash for May"],
    [{ pages: [...one, page("reports/june")] }, "writer wrote 2 pages"],
    [{ pages: [...one, page("reports/june")], trashed: true }, "writer moved 2 pages to the trash"],
    [{ pages: one, judged: "approved" }, "writer approved May"],
    // Scenario: page-runs: The next agent gets a draft that is not signed
    [{ pages: one, judged: "let_on" }, "writer let the work go on with May, which is not signed yet"],
    [{ pages: one, judged: "refused", words: "June is missing" }, "writer refused May"],
    [{ pages: one, words: "Too long" }, "writer said about May"],
    [{ pages: one, task: "sys/tasks/a" }, "writer finished May"],
    [{ pages: one, task: "sys/tasks/a", title: "Write `reports/may.md`" }, "writer finished Write reports/may.md"],
    [{ pages: one, task: "sys/tasks/a", under: "teas/zhu", called: { "teas/zhu": "Zhu" }, words: "Yes." }, "writer answered a question under Zhu"],
    [{ pages: one, task: "sys/tasks/a", under: "teas/zhu-cha" }, "writer answered a question under Zhu cha"],
    [{ act: "not_sure", task: "sys/tasks/a", words: "Which money?" }, "writer is not sure: Which money?"],
    [{ act: "learned", pages: [page("tips/a")] }, "writer learned: May"],
    [{ words: "changed how teas is shown", title: "teas" }, "writer changed how teas is shown"],
    [{ pages: [page("agents/buyer")], judged: "approved" }, "writer approved the handbook of buyer"],
    [{ pages: [page("agents/buyer")] }, "writer wrote a handbook for buyer"],
    [{ pages: [page("sys/folders/shop")] }, "writer suggested what comes in from the folder shop"],
    [{ pages: [page("sys/folders/shop", 2)] }, "writer changed what comes in from the folder shop"],
    [{ pages: [page("playbooks/month", 2)] }, "writer changed the playbook May"],
  ];
  for (const [own, wanted] of said) expect(words([entry(own)])).toEqual([wanted]);
});

test("what a folder brought on one day is one row, also in more than one part", () => {
  const parts = [from(6, page("a/d")), from(6, page("a/a"), page("a/b"), page("a/c"))];
  expect(words(parts)).toEqual(["Brought in 4 pages from the folder shop"]);
  // A page that came in and changed on that day came in.
  expect(words([from(6, page("a/a", 2)), ...parts])).toEqual(["Brought in 4 pages from the folder shop"]);
  expect(words([from(6, page("a/a", 2)), from(6, page("a/b", 3), page("a/e"))])).toEqual(["Brought in 1 page from the folder shop, and 2 pages changed"]);
  expect(words([from(6, page("a/a", 2)), from(6, page("a/b", 3))])).toEqual(["2 pages from the folder shop changed"]);
  expect(words([from(7, page("a/d")), from(6, page("a/a"), page("a/b"))])).toHaveLength(2);
  expect(words([from(6, page("a/d")), entry({ pages: [page("b")] }), from(6, page("a/a"), page("a/b"))])).toHaveLength(3);
  expect(words([{ ...from(6, page("a/d", 2), page("a/e", 2)), trashed: true }, from(6, page("a/a"), page("a/b"))])).toEqual(["2 pages from the folder shop went to the trash", "Brought in 2 pages from the folder shop"]);
  expect(words([{ ...from(6, page("a/d")), title: "The list" }])).toEqual(["Brought in The list from the folder shop"]);
  expect(words([{ ...from(6, page("a/d", 2)), title: "The list" }])).toEqual(["The list changed in the folder shop"]);
});

test("a number that is not whole says so", () => {
  const parts = [from(6, page("a/d")), from(6, page("a/a"), page("a/b"))];
  expect(words(parts, false)).toEqual(["Brought in at least 3 pages from the folder shop"]);
  expect(words([...parts, entry({ pages: [page("b")] })], false)[0]).toBe("Brought in 3 pages from the folder shop");
});

test("a row leads to what it is about, and says where that is", () => {
  const [row] = rowsOf([entry({ by: "people/ana", pages: [page("reports/2026/may", 3)] })], "people/ana", true);
  expect(row).toMatchObject({ sentence: ["You changed ", { own: "May" }], place: "Reports", to: "/pages/reports/2026/may?v=3", kind: "Did", who: "people/ana", others: [] });
  const [work] = rowsOf([entry({ task: "sys/tasks/run/a", words: "Done.", pages: [page("a/one"), page("a/two"), page("a/x"), page("a/y")], called: { "a/one": "Prices", "a/two": "prices" } })], "people/ana", true);
  expect(work).toMatchObject({ to: "/t/run/a", says: ["Done."], more: 1 });
  expect(work?.others).toEqual([
    { key: "a/one", name: "Prices (one)", to: "/pages/a/one?v=1" },
    { key: "a/two", name: "prices (two)", to: "/pages/a/two?v=1" },
    { key: "a/x", name: "X", to: "/pages/a/x?v=1" },
  ]);
  const [asked] = rowsOf([entry({ act: "not_sure", task: "sys/tasks/a", title: "North", words: "Which money?", pages: [page("sys/drafts/a/north")] })], "people/ana", true);
  expect(asked).toMatchObject({ kind: "Not sure", says: ["About North"], others: [{ name: "a draft", to: "/w/sys/drafts/a/north?v=1" }] });
  const [answered] = rowsOf([entry({ task: "sys/tasks/a", under: "teas/zhu", title: "Is it mild?", words: "Yes.", pages: [page("teas/zhu")] })], "people/ana", true);
  expect(answered).toMatchObject({ to: "/pages/teas/zhu", says: ["Is it mild?", "Yes."], others: [] });
  expect(rowsOf([from(6, page("a/d"), page("a/e"))], "people/ana", true)[0]).toMatchObject({ to: "/w/sys/folders/shop", others: [], place: "A", who: null });
  expect(rowsOf([entry({ pages: [page("a/one")] }), entry({ pages: [page("a/one")] })], "people/ana", true).map(({ id }) => id)).toHaveLength(2);
});

test("two rows never have the same name for the page", () => {
  const twice = rowsOf([entry({ pages: [page("a/one")] }), entry({ pages: [page("a/one")] })], "people/ana", true).map(({ id }) => id);
  expect(new Set(twice).size).toBe(2);
});

test("each act says where it was, as the side calls it", () => {
  const placeOf = (key: string) => rowsOf([entry({ pages: [page(key)] })], "people/ana", true)[0]?.place;
  expect([placeOf("shop/spring"), placeOf("agents/buyer"), placeOf("home"), placeOf("sys/folders/shop")]).toEqual(["Shop", "Members", "", ""]);
});

test("a page that changed says what changed in it", () => {
  const changed = { values: [{ name: "price", was: "1.20", now: "1.50" }], more: 0, text: false };
  const entry = (own: object) => ({ at: "2026-02-06T09:00:00Z", by: "agents/writer", act: "did", title: "Milk", pages: [{ key: "products/milk", version: 2 }], changed, ...own }) as JournalEntry;
  const says = (...all: JournalEntry[]) => rowsOf(all, "people/ana", true).map((row) => row.says);
  expect(says(entry({}))).toEqual([["Changed Price to 1.50, it was 1.20"]]);
  expect(says(entry({ task: "sys/tasks/a", words: "Read it" }))).toEqual([["Read it", "Changed Price to 1.50, it was 1.20"]]);
  // Two acts that stand in one row are compared with two versions.
  const brought = entry({ folder: "sys/folders/shop" });
  expect(says(brought)).toEqual([["Changed Price to 1.50, it was 1.20"]]);
  expect(says(brought, brought)).toEqual([[]]);
});

/// Scenario: web-frame: No raw key in the words of the app
test("steps that were read from a page have no address in the journal", () => {
  expect(words([entry({ by: "people/ana", pages: [page("sys/steps/f9ab-1")], title: "sys/steps/f9ab-1", judged: "approved" })])).toEqual(["You approved the steps of a page"]);
  expect(words([entry({ pages: [page("sys/drafts/a/may")], title: "May", judged: "approved" })])).toEqual(["writer approved May"]);
});

/// Scenario: web-frame: The journal by days
test("each day has its own acts, and the last two have a word", () => {
  const rows = rowsOf([entry({ at: at(6, 9) }), entry({ at: at(6, 8) }), entry({ at: at(5, 9) }), entry({ at: at(1, 9) })], "people/ana", true);
  expect(byDay(rows, new Date(2026, 1, 6, 12)).map(({ name, rows }) => [name, rows.length])).toEqual([["Today", 2], ["Yesterday", 1], ["Sunday 1 February", 1]]);
});
