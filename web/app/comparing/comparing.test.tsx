import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Block, Comparison, Mark } from "../../client/shapes.ts";
import { Compared } from "./index.tsx";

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
  const line = { shape: "code", text: "<b>hi</b>", marks: [], change: "new" } as Block;
  expect(drawn({ source: { lines: [line], total: 3 } })).toContain("&lt;b&gt;hi&lt;/b&gt;");
  expect(read({ source: { lines: [line], total: 3 } })).toContain("2 more lines changed.");
});
