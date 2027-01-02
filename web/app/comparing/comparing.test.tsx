import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Block, Comparison, Mark } from "../../client/shapes.ts";
import { changesOf, Compared, FromTo, isToldByProperties, forReaders, sameWords } from "./index.tsx";

const drawn = (told: Comparison, isWhole = false) => renderToStaticMarkup(<Compared told={told} isWhole={isWhole} />);
/** What a screen reader says, and what stands there without color. */
const read = (told: Comparison, isWhole = false) =>
  drawn(told, isWhole)
    .replace(/<[^>]*>/g, " ")
    .replace(/&#x27;/g, "'")
    .replace(/\s+/g, " ")
    .trim();
const words = (text: string, own: Partial<Block> = {}, ...marks: Mark[]) => ({ shape: "paragraph", text, marks, ...own }) as Block;
const table = (own: Partial<Block>): Block => ({ shape: "table", text: "", marks: [], heading: "Prices", columns: ["Tea", "Price"], rows: [["Zhu", "1.50"], ["Assam", "2.00"], ["Odd", "3.00"]], ...own }) as Block;
const same = { cells: [], new_rows: [], gone_rows: [], new_columns: [], gone_columns: [], reordered: null };

/// Scenario: web-pages: A page is out of date
test("a property that changed is told by the name and the value that its page shows, and a link by its title", () => {
  const properties = [
    { name: "stock", called: "Grams left", type: "number", was: "310", now: "140" },
    { name: "supplier", called: "Supplier", type: "page", was: null, now: "[[suppliers/hillfoot-heritage]]" },
    { name: "asks", called: "Asks", type: "who", was: ["people/ruta"], now: null },
  ];
  const told: Comparison = { blocks: [words("It stays.")], properties, titles: { "suppliers/hillfoot-heritage": "Hillfoot Heritage" } };
  expect(read(told)).toBe("Grams left gone: 310 new: 140 Supplier new: Hillfoot Heritage Asks gone: Ruta nothing now");
  expect(isToldByProperties(told)).toBe(true);
  for (const more of [{ blocks: [words("It came.", { change: "new" as const })] }, { not_compared: "too long" }, { also: [{ name: "title", was: "a", now: "b" }] }, { too_large: true }, { source: { lines: [words("x")], total: 1 } }]) expect(isToldByProperties({ ...told, ...more }), JSON.stringify(more)).toBe(false);
  // A server that does not name them yet says nothing here.
  expect(isToldByProperties({ blocks: [words("It stays.")] })).toBe(false);
});

test("a link in a text is told by the title of its page, unless only a part of it changed", () => {
  const titles = { "varieties/red-kuri": "Red Kuri" };
  const one = (text: string, own: Partial<Block> = {}) => read({ blocks: [words(text, { change: "new", ...own })], titles });
  expect(one("Ask [[varieties/red-kuri]] or [[varieties/red-kuri|Red Kuri]] first")).toBe("New paragraph Ask Red Kuri or Red Kuri first");
  // Other words do not hide where it leads, and a page that nobody named has its address in words.
  expect(one("See [[varieties/red-kuri|this one]] and [[suppliers/mill-end]]")).toBe("New paragraph See this one (Red Kuri) and Mill end");
  const other = { change: "changed" as const, ins: [[6, 7]] as [number, number][], was: { text: "[[teas/a]]", marks: [], del: [[7, 8]] as [number, number][] } };
  expect(one("[[teas/b]]", other)).toContain("[[teas/");
});

test("what is new, what is gone and what is other are said in words", () => {
  const told = { blocks: [words("It stays."), words("It came.", { change: "new" }), words("It went.", { change: "gone" })] };
  expect(read(told)).toBe("New paragraph It came. Gone paragraph It went.");
  expect(drawn(told)).toContain("<del>");
  expect(drawn(told)).toContain("<ins>");
  // With everything around it, what stays is there and has no mark.
  expect(read(told, true)).toBe("It stays. New paragraph It came. Gone paragraph It went.");
});

test("a sentence in other words stands there as it was and as it is, with the parts that differ", () => {
  const one = words("It costs 1.50 now.", { change: "changed", ins: [[9, 13]], was: { text: "It costs 1.20 now.", marks: [], del: [[9, 13]] } });
  expect(read({ blocks: [one] })).toBe("Before It costs gone: 1.20 now. Now It costs new: 1.50 now.");
});

test("a look goes on through a part that changed, and no word is lost", () => {
  const one = words("one two", { change: "changed", ins: [[4, 7]], was: { text: "one", marks: [], del: [] } }, [0, 7, "strong"]);
  expect(drawn({ blocks: [one] })).toContain('<strong>one </strong><ins><span class="unseen">new: </span><strong>two</strong></ins>');
});

test("where a link leads is read, also if only that changed and if it cannot be pressed", () => {
  const link = (to: string): Mark => [0, 5, "link", to];
  const one = words("price list", { change: "changed", ins: [], was: { text: "price list", marks: [link("https://shop.example/a")], del: [] } }, link("https://other.example/a"));
  expect(read({ blocks: [one] })).toBe("Before price gone: (https://shop.example/a) list Now price new: (https://other.example/a) list");
  expect(read({ blocks: [words("press", { change: "new" }, link("javascript:alert(1)"))] })).toContain("(javascript:alert(1))");
  expect(drawn({ blocks: [words("press", { change: "new" }, link("javascript:alert(1)"))] })).not.toContain("href");
  // An address that stands there already is not said twice.
  expect(read({ blocks: [words("https://a.example", { change: "new" }, [0, 17, "link", "https://a.example"])] })).toBe("New paragraph https://a.example");
});

test("the same words in another place of the page do not look as if nothing changed", () => {
  const one = { ...words("Prices"), shape: "heading", level: 2, change: "changed", ins: [], was: { text: "Prices", marks: [], del: [] } } as Block;
  expect(read({ blocks: [one] })).toBe("Now Prices The words are the same, but they stand in the text in another way.");
});

test("cells of a table are marked one by one, and rows that are the same are counted", () => {
  const one = table({ change: "changed", ...same, cells: [[0, 1, "1.20"]], new_rows: [2], gone_rows: [["Keemun", "4.00"]] });
  expect(read({ blocks: [one] })).toBe("Changed table Tea Price Zhu gone: 1.20 new: 1.50 New row: Odd 3.00 Gone row: Keemun 4.00 1 row is the same.");
  expect(read({ blocks: [one] }, true)).toContain("Assam");
  // Nothing stood there, and nothing stands there now.
  expect(read({ blocks: [table({ change: "changed", ...same, cells: [[0, 1, ""]] })] })).toContain("gone: empty new: 1.50");
  const other = table({ rows: [["Zhu", ""]], change: "changed", ...same, cells: [[0, 1, "1.20"]] });
  expect(read({ blocks: [other] })).toContain("gone: 1.20 new: empty");
});

test("columns that came or went and another order are said", () => {
  const one = table({ change: "changed", ...same, new_columns: [1], gone_columns: ["Left"], reordered: "rows" });
  const said = read({ blocks: [one] });
  // Each row has something new, so each is there.
  expect(said).toContain("New column: Price Zhu 1.50 Assam 2.00 Odd 3.00");
  expect(said).toContain("Columns that are gone: Left");
  expect(said).toContain("The rows are in another order than before.");
});

test("a long table says how much of it is not drawn yet", () => {
  const rows = Array.from({ length: 450 }, (_, at) => [`tea ${at}`, "1"]);
  const said = read({ blocks: [table({ rows, change: "new" })] });
  expect(said).toContain("tea 199");
  expect(said).not.toContain("tea 200");
  expect(said).toContain("Show the other 250 rows");
  const gone = read({ blocks: [table({ change: "changed", ...same, gone_rows: rows })] });
  expect(gone).toContain("Show the other 250 rows");
});

test("a chart says what only it shows", () => {
  const chart = (own: object) => ({ shape: "chart", text: "", marks: [], label: "Tea", value: "Price", table: 0, points: [], line: true, ...own }) as unknown as Block;
  expect(read({ blocks: [chart({ change: "changed", other_table: true, drawn_before: "bars" })] })).toBe("Changed chart Price by Tea, drawn as a line. Before, it was drawn as bars. Before, it showed another table.");
});

test("nobody overlooks that something has no mark", () => {
  const told = { blocks: [words("Same.")], not_compared: "the source also changed in a way that this page cannot mark" };
  expect(read(told)).toBe("The source also changed in a way that this page cannot mark. Read all of it before you decide.");
  expect(drawn(told)).toContain('role="note"');
  expect(read({ blocks: [words("Same.")], left_out: ["a hidden note"] })).toBe("The words are the same. The source of this text holds words that are not shown above: a hidden note");
  expect(read({ too_large: 9 })).toBe("This text is too large to show here.");
});

test("it says that the words are the same only if that was found", () => {
  expect(read({ blocks: [words("Same.")] })).toBe("The words are the same.");
  // Nothing was compared, so all of it is shown.
  expect(read({ blocks: [words("All.")], since: null })).toBe("All.");
  expect(read({ blocks: [words("All.")], change: "new" })).toBe("All.");
  // Whether something changed is not known without the words.
  expect(read({})).toBe("");
});

test("what changed besides the words, and in the source of a page, is there too", () => {
  expect(read({ also: [{ name: "title", was: "Zhu", now: "Zhu tea" }, { name: "due", was: "2026-02-06", now: "" }] })).toBe("Also changed title gone: Zhu new: Zhu tea due gone: 2026-02-06 nothing now");
  // A property that nobody named is written as on the page.
  expect(changesOf({ properties: [{ name: "price", called: "price", was: "11.40", now: "13.20" }] } as Comparison)).toEqual([{ name: "Price", was: "11.40", now: "13.20" }]);
  // A value that stands alone needs no name.
  expect(read({ also: [{ name: "value", was: "50", now: "70" }] })).toBe("gone: 50 new: 70");
  expect(read({ also: [{ name: "value", was: "50", now: "70" }, { name: "due", was: "", now: "2026-02-06" }] })).toBe("gone: 50 new: 70 Also changed due new: 2026-02-06");
  const line = { shape: "code", text: "<b>hi</b>", marks: [], change: "new" } as Block;
  expect(drawn({ source: { lines: [line], total: 3 } })).toContain("&lt;b&gt;hi&lt;/b&gt;");
  expect(read({ source: { lines: [line], total: 3 } })).toContain("2 more lines changed.");
});

test("a link by the words of its page has a title too, and an empty property that came or went is told", () => {
  const properties = [
    { name: "sort", called: "Variety", type: "page", was: null, now: "[[Little Gem]]" },
    { name: "note", called: "Note", was: null, now: null },
  ];
  const told: Comparison = { blocks: [words("See [[Little Gem]].", { n: 1 })], properties, titles: { "varieties/little-gem": "Little Gem lettuce", "Little Gem": "Little Gem lettuce" } };
  expect(read(told)).toBe("Variety new: Little Gem lettuce Note nothing now");
  expect(isToldByProperties(told)).toBe(true);
  const line = (was: string, now: string) => renderToStaticMarkup(<FromTo one={{ name: "Note", was, now }} />);
  expect(line("", "")).not.toContain("nothing");
  expect(line("a", "")).toContain("nothing");
});

test("two versions have the same words only if nothing at all that a person reads is another", () => {
  const told: Comparison = { since: 4, blocks: [words("It stays.")], also: [] };
  expect(sameWords(told)).toBe(true);
  expect(sameWords({ ...told, also: [{ name: "known by", was: "asserted", now: "derived" }] }), "how a program came to know it").toBe(true);
  const others: Partial<Comparison>[] = [{ blocks: [words("It came.", { change: "new" })] }, { blocks: null }, { since: null }, { change: "new" }, { not_compared: "too long" }, { too_large: true }, { left_out: ["a word"] }, { also: [{ name: "title", was: "a", now: "b" }] }, { also: [{ name: "sources", was: "a", now: "b" }] }, { also: [{ name: "status", was: "supported", now: "disputed" }] }, { properties: [{ name: "stock", called: "Stock", was: "1", now: "2" }] }, { source: { lines: [words("x")], total: 1 } }];
  for (const more of others) expect(sameWords({ ...told, ...more }), JSON.stringify(more)).toBe(false);
});

test("for a reader the words of programs are left out, and a mark against the page is not", () => {
  const also = [{ name: "known by", was: "asserted", now: "derived" }, { name: "status", was: "supported", now: "proposed" }];
  const marked = { name: "status", was: "supported", now: "disputed" };
  const title = { name: "title", was: "a", now: "b" };
  expect(forReaders({ also: [...also, title] }).also).toEqual([title]);
  expect(forReaders({ also: [marked] }).also).toEqual([marked]);
});
