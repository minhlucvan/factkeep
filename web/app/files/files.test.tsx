import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { FileLook, LookedCell, LookedParagraph } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { columnName, linesOf, nextChanged, step, whatOf } from "./grid.ts";
import { Grid, Missing, Simple } from "./shown.tsx";
import { changedIn, isAllTold, isOpening, noWords, notShown, piecesOf, whatChanged, whyUnopened } from "./says.ts";

const cell = (at: string, row: number, column: number, more: Partial<LookedCell> = {}): LookedCell => ({ at, row, column, shows: at, ...more });
const words = (at: string, shows: string, more: Partial<LookedParagraph> = {}): LookedParagraph => ({ at, area: "body", shows, ...more });
const look = (more: Partial<FileLook>): FileLook => ({ name: "may.xlsx", size: 900, kind: "excel", search: "all", ...more });

/// Scenario: file-views: Excel
test("a sheet shows its cells with their addresses", () => {
  const cells = [cell("A1", 1, 1, { shows: "Tea" }), cell("C2", 2, 3, { shows: "2026-05-02", is_value: true }), cell("B4", 4, 2, { shows: "<b>12</b>" })];
  const html = renderToStaticMarkup(<Grid sheet="May" cells={cells} />);
  for (const name of ["A", "B", "C"]) expect(html).toContain(`>${name}</th>`);
  for (const row of [1, 2, 3, 4]) expect(html).toContain(`>${row}</th>`);
  expect(html).toContain("Tea");
  expect(html).toContain("&lt;b&gt;12");
  expect([columnName(1), columnName(26), columnName(27), columnName(703), columnName(16384)]).toEqual(["A", "Z", "AA", "AAA", "XFD"]);
});

test("a small gap stands there empty, and a large one is left out", () => {
  expect(linesOf([2, 5, 90, 5, 91])).toEqual([1, 2, 3, 4, 5, 90, 91]);
  expect(linesOf([])).toEqual([]);
  expect(linesOf([40, 41])).toEqual([40, 41]);
});

/// Scenario: file-views: One cell
test("only the cell that somebody changed has a mark, with both values", () => {
  const cells = [cell("B6", 6, 2, { shows: "9", is_value: true }), cell("B7", 7, 2, { shows: "14", was: "12", change: "changed", is_value: true }), cell("B9", 9, 2, { shows: "23", was: "21", change: "follows", formula: "SUM(B6:B7)", is_value: true })];
  const html = renderToStaticMarkup(<Grid sheet="May" cells={cells} />);
  expect(html.match(/<del/g)).toHaveLength(1);
  expect(html.match(/<ins/g)).toHaveLength(1);
  expect(html).toMatch(/<del[^>]*>.*12.*<\/del>.*<ins[^>]*>.*14.*<\/ins>/);
  expect(html).toContain("23");
  expect(html).not.toContain("21");
  expect(whatOf(cells[2]!)).toBe("=SUM(B6:B7), 21 before");
  expect(whatOf(cells[1]!)).toBe("14, 12 before");
});

test("a formula that nobody calculated is no empty cell", () => {
  const sum: LookedCell = { at: "B9", row: 9, column: 2, formula: "SUM(B2:B7)" };
  expect(renderToStaticMarkup(<Grid sheet="May" cells={[sum]} />)).toContain("=SUM(B2:B7)");
  expect(whatOf({ ...sum, change: "changed", was_formula: "SUM(B2:B6)" })).toBe("=SUM(B2:B7), =SUM(B2:B6) before");
  expect(whatOf({ at: "B9", row: 9, column: 2, change: "gone", was: "7" })).toBe("Empty now, 7 before");
});

test("the arrows go from cell to cell, and stay in the sheet", () => {
  const [rows, columns] = [[1, 2, 40], [1, 2, 3]];
  expect(step({ row: 2, column: 2 }, "ArrowDown", rows, columns)).toEqual({ row: 40, column: 2 });
  expect(step({ row: 40, column: 2 }, "ArrowDown", rows, columns)).toEqual({ row: 40, column: 2 });
  expect(step({ row: 1, column: 1 }, "ArrowLeft", rows, columns)).toEqual({ row: 1, column: 1 });
  expect(step({ row: 1, column: 2 }, "End", rows, columns)).toEqual({ row: 1, column: 3 });
  expect(step({ row: 1, column: 2 }, "a", rows, columns)).toBeUndefined();
});

test("the next change is found from where a person stands, and after the last comes the first", () => {
  const cells = [cell("A1", 1, 1), cell("B2", 2, 2, { change: "new" }), cell("A3", 3, 1, { change: "follows" }), cell("C3", 3, 3, { change: "gone" })];
  expect(nextChanged(cells, undefined)?.at).toBe("B2");
  expect(nextChanged(cells, { row: 2, column: 2 })?.at).toBe("C3");
  expect(nextChanged(cells, { row: 3, column: 3 })?.at).toBe("B2");
  expect(nextChanged(cells.slice(0, 1), undefined)).toBeUndefined();
});

/// Scenario: file-views: Word
test("a text shows its headings, words and tables in order", () => {
  const table = (row: number, column: number) => ({ table: { number: 1, row, column } });
  const all = [words("paragraph 1", "Weekly plan", { level: 1 }), words("paragraph 2", "Order milk."), words("paragraph 3", "Tea", table(1, 1)), words("paragraph 4", "black", table(1, 1)), words("paragraph 5", "7 boxes", table(1, 2)), words("paragraph 6", "Milk", table(2, 1)), words("paragraph 7", "Done.")];
  expect(piecesOf(all).map((piece) => ("rows" in piece ? piece.rows.map((row) => row.map(({ all }) => all.length)) : piece.one.shows))).toEqual(["Weekly plan", "Order milk.", [[2, 1], [1]], "Done."]);
  const html = renderToStaticMarkup(<Simple paragraphs={all} />);
  expect(html.indexOf("<h2><bdi>Weekly plan</bdi></h2>")).toBeGreaterThan(-1);
  expect(html.indexOf("Order milk.")).toBeLessThan(html.indexOf("<table"));
  expect(html.indexOf("</table>")).toBeLessThan(html.indexOf("Done."));
});

const may = (changed: number, more: Partial<FileLook> = {}) => look({ sheets: [{ name: "May", cells: 2, ...(changed && { changed }) }], ...more });

test("one line says what changed, also in what nobody sees here", () => {
  expect(whatChanged(may(1, { unseen_changes: [] }), 1, true)).toBe("1 change since version 1.");
  expect(whatChanged(may(2, { unseen_changes: [{ what: "chart", change: "gone", count: 1 }, { what: "formatting", change: "changed" }] }), 1, true)).toBe("2 changes since version 1. Also different, but not shown here: 1 chart is gone, formatting changed.");
  expect(whatChanged(may(0, { unseen_changes: [{ what: "chart", change: "new", count: 1 }] }), 1, true)).toBe("Different from version 1, but not shown here: 1 chart is new.");
  expect(whatChanged(may(0, { unseen_changes: [] }), 1, true)).toBe("Saved again, without a change that you can see.");
  // Only the title of its page is another one, so nobody saved the file again.
  expect(whatChanged(may(0, { unseen_changes: [] }), 1, false)).toBe("No change since version 1.");
  // More of a long text is still to come.
  expect(whatChanged(look({ unseen_changes: [], next: 5000 }), 1, true)).toBe("No change so far since version 1.");
  for (const none of [undefined, null]) expect(whatChanged(may(1), none, true)).toBeUndefined();
  expect(whatChanged(may(1, { not_compared: "new" }), 1, true)).toBeUndefined();
});

test("what can do harm or was hidden comes first, and what nobody knows has a name too", () => {
  const said = (...unseen_changes: NonNullable<FileLook["unseen_changes"]>) => whatChanged(may(0, { unseen_changes }), 1, true)?.replace(/^.*: /, "");
  expect(said({ what: "formatting", change: "changed" }, { what: "other", change: "changed" }, { what: "hidden", change: "new" }, { what: "link_outside", change: "changed" }, { what: "picture", change: "new", count: 2 }, { what: "macro", change: "new" })).toBe("some macros are new, some links that lead out changed, something is hidden now, formatting changed, 2 pictures, sounds or films are new, something else in the file.");
  expect(said({ what: "hidden", change: "gone" }, { what: "hidden", change: "changed" })).toBe("something is no longer hidden, what is hidden changed.");
  expect(said({ what: "chart", change: "changed", count: 1 }, { what: "tracked_change", change: "gone" }, { what: "comment", change: "new" })).toBe("1 chart changed, some tracked changes are gone, some comments are new.");
  // A server that is newer than this page can name a kind that it does not know. Nobody has to hear that twice.
  expect(said({ what: "hologram" as "chart", change: "new", count: 3 }, { what: "constructor" as "chart", change: "new" }, { what: "other", change: "gone" })).toBe("something else in the file.");
  expect(said({ what: "macro", change: "moved" as "new" })).toBe("some macros changed.");
  // Without a number it can be one of several, and nobody may think that none is left.
  expect(said({ what: "macro", change: "gone" })).toBe("some macros are gone.");
});

test("the warning goes only if all that changed is told", () => {
  for (const file of [may(1, { unseen_changes: [] }), may(0, { unseen_changes: [{ what: "chart", change: "new", count: 1 }] }), may(0, { unseen_changes: [] })]) expect(isAllTold(file, 1)).toBe(true);
  // Without the list nobody compared what is not shown, whatever has a mark.
  expect(isAllTold(may(1), 1)).toBe(false);
  expect(isAllTold(look({ unseen_changes: [], next: 5000 }), 1)).toBe(false);
  expect(isAllTold(may(1, { unseen_changes: [], not_compared: "old_unopened" }), 1)).toBe(false);
  expect(isAllTold(may(1, { unseen_changes: [], unopened: { why: "damaged", says: "" } }), 1)).toBe(false);
  expect(isAllTold(may(1, { unseen_changes: [] }), undefined)).toBe(false);
});

test("a search leads to one cell or one paragraph", () => {
  const cells = [cell("A1", 1, 1), cell("B7", 7, 2, { shows: "443" })];
  expect(renderToStaticMarkup(<Grid sheet="May" cells={cells} aim="B7" />)).toMatch(/<b>B7<\/b>.*aria-selected="true"[^>]*><bdi>443/);
  expect(renderToStaticMarkup(<Grid sheet="May" cells={cells} aim="Z9" />)).not.toContain('aria-selected="true"');
  const html = renderToStaticMarkup(<Simple paragraphs={[words("paragraph 1", "a", { change: "gone", was: "b" }), words("paragraph 1", "Milk"), words("paragraph 2", "Tea")]} aim="paragraph 1" />);
  expect(html.match(/aria-current/g)).toHaveLength(1);
  expect(html).toMatch(/aria-current="location"><bdi>Milk/);
});

test("slides come one after the other, and what is only for the speaker says so", () => {
  const html = renderToStaticMarkup(<Simple slides={[{ number: 1, title: "Milk plan" }, { number: 2, hidden: true }]} paragraphs={[words("slide 1, paragraph 1", "Milk plan", { area: "slide", slide: 1 }), words("slide 1, notes 1", "Speak slowly", { area: "slide_notes", slide: 1 }), words("slide 2, paragraph 1", "40 boxes", { area: "slide", slide: 2 })]} />);
  for (const said of ["Slide 1", "Notes for the speaker", "Speak slowly", "Slide 2, hidden", "40 boxes"]) expect(html).toContain(said);
});

test("a slide without words is one too, and a slide that is gone is not left out", () => {
  const slides = [{ number: 1 }, { number: 2 }];
  const all = [words("a", "40 boxes", { area: "slide", slide: 1 }), { at: "b", area: "slide", slide: 3, change: "gone", was: "Ask Ben" } as const];
  const html = renderToStaticMarkup(<Simple slides={slides} paragraphs={all} />);
  for (const said of ["Slide 1", "Slide 2", "Slide 3, gone", "Ask Ben"]) expect(html).toContain(said);
  // While more is to come, nobody says that a slide has no words.
  expect(renderToStaticMarkup(<Simple slides={slides} paragraphs={all.slice(0, 1)} isPart />)).not.toContain("Slide 2");
});

/// Scenario: file-views: A chart and a comment
test("what is not shown is named, with how many there are", () => {
  expect(notShown(look({}))).toBeUndefined();
  expect(notShown(look({ not_shown: [{ what: "chart", count: 1 }, { what: "comment", count: 3 }] }))).toBe("Not shown here: 1 chart and 3 comments.");
  expect(notShown(look({ not_shown: [{ what: "macro" }, { what: "no_result", count: 2 }, { what: "other", parts: ["xl/new.xml"] }] }))).toBe("Not shown here: macros, the results of 2 formulas and 1 other part.");
  // A server that is newer than this page can name a kind that it does not know.
  expect(notShown(look({ not_shown: [{ what: "hologram" as "chart", count: 2, parts: ["xl/h.xml"] }] }))).toBe("Not shown here: 1 other part.");
  // Those names tell a reader nothing, but whoever says yes can see all of them.
  const parts = ["docProps/app.xml", "ppt/slideMasters/slideMaster1.xml"];
  expect(notShown(look({ not_shown: [{ what: "other", parts }] }))).toBe("Not shown here: 2 other parts.");
  const html = renderToStaticMarkup(<Missing file={look({ not_shown: [{ what: "chart", count: 1 }, { what: "other", parts }] })} />);
  expect(html).toContain("<summary>Not shown here: 1 chart and 2 other parts.</summary>");
  expect(html).not.toContain("<details open");
  for (const part of parts) expect(html).toContain(part);
  expect(renderToStaticMarkup(<Missing file={look({ not_shown: [{ what: "chart", count: 1 }] })} />)).not.toContain("details");
});

/// Scenario: file-views: Too large, locked or damaged
test("why a file does not open is said in a few words", () => {
  expect(whyUnopened("too_large")).toBe("This file is too large to show here.");
  expect(whyUnopened("locked")).toBe("This file has a password, so it cannot be shown here.");
  expect(whyUnopened("old")).toBe("This is an old kind of file, which cannot be shown here.");
  expect(whyUnopened()).toBe("This file cannot be shown here.");
  expect(whyUnopened("damaged")).toBe("This file is damaged, so it cannot be shown here.");
});

test("a server that opens another file is asked again, and says nothing of a fault", () => {
  const busy = new Refusal(503, { code: "busy", message: "another file is being opened" });
  expect(isOpening(busy)).toBe(true);
  expect(isOpening(undefined)).toBe(true);
  expect(isOpening(new Refusal(404, { code: "not_found", message: "there is nothing" }))).toBe(false);
});

test("a file of which nothing stands here never looks like an empty one", () => {
  expect(noWords(look({ kind: "other" }))).toBe("This file cannot be shown here.");
  expect(noWords(look({ kind: "word" }))).toBe("There are no words in this file.");
  expect(noWords(look({ kind: "word", paragraphs: [words("paragraph 1", "a")] }))).toBeUndefined();
  expect(noWords(look({ kind: "powerpoint", slides: [{ number: 1 }] }))).toBeUndefined();
  expect(noWords(look({ sheet: "May", sheets: [{ name: "May", cells: 0 }] }))).toBeUndefined();
});

test("the number of changes counts all sheets, or the paragraphs that are here", () => {
  expect(changedIn(look({ sheets: [{ name: "May", cells: 9, changed: 1 }, { name: "June", cells: 2, changed: 2 }] }))).toBe(3);
  expect(changedIn(look({ kind: "word", paragraphs: [words("paragraph 1", "a", { change: "new" }), words("paragraph 2", "b")] }))).toBe(1);
});
