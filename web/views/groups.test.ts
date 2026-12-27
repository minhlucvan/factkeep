import { expect, test } from "vitest";

import type { Held } from "../client/shapes.ts";
import { withChange, type Group } from "./groups.ts";

const row = (key: string, kind: Held) => ({ key, fields: { kind, left: "1" } as Record<string, Held> });
const board = (): Group[] => [
  { name: "black", count: 120, rows: [row("keemun", "black"), row("assam", ["black", "green"])] },
  { name: "green", count: 1, rows: [row("assam", ["black", "green"])] },
  { name: null, count: 1, rows: [row("plain", null)] },
];
const is = (key: string) => (row: { key: string }) => row.key === key;
const told = (groups: Group[]) => groups.map(({ name, count, rows }) => `${name} ${count}: ${rows.map((one) => one.key).join(" ")}`);

test("a page goes into its new group at once", () => {
  const groups = withChange(board(), "kind", is("keemun"), "kind", "green");
  expect(told(groups)).toEqual(["black 119: assam", "green 2: keemun assam", "null 1: plain"]);
  expect(groups[1]?.rows[0]?.fields).toEqual({ kind: "green", left: "1" });
});

test("a page without a value, with several, and with a new one", () => {
  expect(told(withChange(board(), "kind", is("assam"), "kind", null))).toEqual(["black 119: keemun", "green 0: ", "null 2: assam plain"]);
  expect(told(withChange(board(), "kind", is("assam"), "kind", ["green"]))).toEqual(["black 119: keemun", "green 1: assam", "null 1: plain"]);
  expect(told(withChange(board(), "kind", is("plain"), "kind", "white"))).toEqual(["black 120: keemun assam", "green 1: assam", "white 1: plain", "null 0: "]);
});

test("another value moves nothing, and a page that is not here changes nothing", () => {
  const groups = withChange(board(), "kind", is("assam"), "left", "900");
  expect(told(groups)).toEqual(told(board()));
  expect(groups.flatMap((group) => group.rows).filter((one) => one.fields.left === "900")).toHaveLength(2);
  const before = board();
  expect(withChange(before, "kind", is("none"), "kind", "green")).toBe(before);
});
