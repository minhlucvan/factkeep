import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { LookedCell } from "../../client/shapes.ts";
import { cellsOf, linesFrom, partOf, rowsIn, separatorIn, textIn, type Line } from "./plain.ts";
import { Lines } from "./plain-shown.tsx";

const bytes = (...all: (string | number[])[]) => Uint8Array.from(all.flatMap((one) => (typeof one === "string" ? [...new TextEncoder().encode(one)] : one)));
const drawn = (lines: readonly Line[]) => renderToStaticMarkup(<Lines lines={lines} />);

/// Scenario: file-views: Plain text
test("a text stands there as it is, and is never read as HTML", () => {
  const html = drawn(linesFrom("Tea\n\n  <b>Milk</b> <script>x()</script>\n"));
  expect(html).toContain("  &lt;b&gt;Milk&lt;/b&gt; &lt;script&gt;");
  expect(html).not.toMatch(/<(b|script)>/);
  expect(html).not.toMatch(/<(ins|del)/);
});

/// Scenario: file-views: Plain text
test("only what changed has a mark", () => {
  expect(linesFrom("a\nb\nc\nd", "a\nb\nd")).toEqual([{ now: "a" }, { now: "b" }, { now: "c", change: "new" }, { now: "d" }]);
  expect(linesFrom("a\nd", "a\nb\nd")).toEqual([{ now: "a" }, { was: "b", change: "gone" }, { now: "d" }]);
  expect(linesFrom("Tea 14 boxes", "Tea 12 boxes")).toEqual([{ now: "Tea 14 boxes", was: "Tea 12 boxes", change: "changed" }]);
  const html = drawn(linesFrom("x\nTea 14 boxes", "x\nTea 12 boxes"));
  expect(html).toMatch(/Tea 1<del>.*2<\/del><ins>.*4<\/ins> boxes/);
  // How a computer ends its lines is seen by nobody.
  expect(linesFrom("a\r\nb", "a\nb").some(({ change }) => change)).toBe(false);
});

test("no difference is lost if two long texts have nothing in common", () => {
  const [was, now] = [Array.from({ length: 9_000 }, (_, at) => `a${at}`), Array.from({ length: 9_001 }, (_, at) => `b${at}`)];
  const lines = linesFrom(["x", ...now, "y"].join("\n"), ["x", ...was, "y"].join("\n"));
  expect(lines.filter(({ change }) => change === "gone")).toHaveLength(9_000);
  expect(lines.filter(({ change }) => change === "new")).toHaveLength(9_001);
  expect([lines[0], lines.at(-1)]).toEqual([{ now: "x" }, { now: "y" }]);
});

test("both versions can be read out of the marks", () => {
  // Any two texts, made by counting: what is not new is the older one, and what is not gone the newer.
  const some = (seed: number) => Array.from({ length: seed % 9 }, (_, at) => "abc"[(seed >> at) % 3]!);
  for (let one = 0; one < 60; one++)
    for (let two = 0; two < 60; two++) {
      const [was, now] = [some(one).join("\n"), some(two * 7).join("\n")];
      const lines = linesFrom(now, was);
      expect(lines.flatMap(({ change, now }) => (change === "gone" ? [] : [now])).join("\n")).toBe(now);
      expect(lines.flatMap(({ change, now, was }) => (change === "new" ? [] : [change ? was : now])).join("\n")).toBe(was);
    }
});

test("signs that turn the order of letters around are seen", () => {
  expect(drawn(linesFrom("pay \u202E001\u202C now"))).toContain("[U+202E]001[U+202C]");
});

test("bytes are a text only if all of them are", () => {
  expect(textIn(bytes("Grüne Bohnen"), false)).toEqual({ text: "Grüne Bohnen" });
  expect(textIn(bytes([0xef, 0xbb, 0xbf], "Tea"), false)).toEqual({ text: "Tea" });
  expect(textIn(bytes([0xff, 0xfe, 0x54, 0, 0x65, 0, 0x61, 0]), false)).toEqual({ text: "Tea" });
  expect(textIn(bytes("PK", [3, 4, 0, 0]), true)).toBeUndefined();
  expect(textIn(bytes("Gr", [0xfc], "ne"), false)).toBeUndefined();
  // Excel on Windows writes a CSV so. That it was guessed is said.
  expect(textIn(bytes("Gr", [0xfc], "ne"), true)).toEqual({ text: "Grüne", isGuessed: true });
});

/// Scenario: file-views: CSV
test("a table is read with commas, semicolons and tabs, and with lines in quotes", () => {
  expect(rowsIn('Tea,"4,20","Loose\nor in bags"\r\nMilk,1,"He said ""yes"""\r\n', ",")).toEqual([["Tea", "4,20", "Loose\nor in bags"], ["Milk", "1", 'He said "yes"']]);
  expect(separatorIn("a;b;c\n1,5;2;3\n")).toBe(";");
  expect(separatorIn("a\tb\n1,5\t2\n")).toBe("\t");
  expect(separatorIn('Name,Note\nTea,"a;b;c;d"\n')).toBe(",");
  expect(separatorIn("only\none\n")).toBe(",");
  expect(rowsIn("a,,\n\nb", ",")).toEqual([["a", "", ""], [""], ["b"]]);
  // Where a quote never ends, a table would swallow the lines after it.
  expect(rowsIn('a,"b\nc,d\n', ",")).toBeUndefined();
  expect(rowsIn('a,"b"c,d\n', ",")).toBeUndefined();
});

/// Scenario: file-views: CSV
test("the cells are those of a workbook, with their addresses and marks", () => {
  const cell = (cells: readonly LookedCell[], at: string) => cells.find((one) => one.at === at);
  const cells = cellsOf([["Tea", "14"], ["Milk", "", "new"]], [["Tea", "12"], ["Milk", "3"], ["Gone"]]);
  expect(cell(cells, "A1")).toEqual({ at: "A1", row: 1, column: 1, shows: "Tea" });
  expect(cell(cells, "B1")).toEqual({ at: "B1", row: 1, column: 2, shows: "14", is_value: true, change: "changed", was: "12" });
  expect(cell(cells, "B2")).toMatchObject({ change: "gone", was: "3" });
  expect(cell(cells, "C2")).toMatchObject({ change: "new", shows: "new" });
  expect(cell(cells, "A3")).toMatchObject({ change: "gone", was: "Gone" });
  expect(cellsOf([["Tea"]]).some(({ change }) => change)).toBe(false);
  expect(["1,5", "-3", "4.20", "12%", "007", "2026-05-02", "Tea 4"].map((one) => cellsOf([[one]])[0]!.is_value === true)).toEqual([true, true, true, true, false, false, false]);
});

test("a long one comes in parts, and says how much of it is here", () => {
  const rows = Array.from({ length: 12_000 }, (_, at) => ({ row: at + 1, size: 5 }));
  expect(partOf(rows, 1, ({ size }) => size, 5_000)).toBe(1_000);
  expect(partOf(rows, 2, ({ size }) => size, 5_000)).toBe(2_000);
  expect(partOf(rows, 99, ({ size }) => size, 5_000)).toBe(12_000);
  // One row that is larger than a part is one.
  expect(partOf([{ size: 9_000 }, { size: 1 }], 1, ({ size }) => size, 5_000)).toBe(1);
  expect(partOf([], 1, () => 1, 5_000)).toBe(0);
});
