import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { LivesIn, stepOf } from "./lives.tsx";

const NOW = Date.parse("2026-12-28T09:00:00Z");
const before = (minutes: number) => new Date(NOW - minutes * 60_000).toISOString();

test("a page that was the same as its file says so with the time, and is green only while that is new", () => {
  expect(stepOf({ at: before(3), is: "same" }, "shop", NOW)).toEqual({ words: "in step", isGreen: true });
  // The page can stand open for hours, and its answer is as old as that.
  expect(stepOf({ at: before(61), is: "same" }, "shop", NOW)).toEqual({ words: "in step", isGreen: false });
});

test("a program that is silent is not called in step, and the line says how to start it", () => {
  for (const is of ["same", "apart", "changed"] as const) {
    const said = stepOf({ at: before(180), is, silent: true }, "shop", NOW);
    expect(said).toEqual({ words: "last looked at", isGreen: false, next: ["Its program seems to have stopped. On the computer of the folder, start it with ", "factkeep folder sync shop --watch"] });
  }
});

test("a page that is not the same says so, and only what a person can find out has a command", () => {
  expect(stepOf({ at: before(3), is: "apart" }, "shop", NOW)).toEqual({ words: "not the same as its file", isGreen: false, next: ["On the computer of the folder, this says why: ", "factkeep folder status shop"] });
  expect(stepOf({ at: before(3), is: "changed" }, "shop", NOW)).toEqual({ words: "changed here since the last look at its file", isGreen: false });
});

test("nothing is said of a round that nobody told of, and nothing at all of a page without a file", () => {
  const file = { folder: "sys/folders/shop", path: "buying/Tea.md" };
  const plain = renderToStaticMarkup(<LivesIn page={{ from_file: file }} />);
  expect(plain).toContain("shop/buying/Tea.md");
  expect(plain).not.toMatch(/step|time|<code/);
  const fresh = renderToStaticMarkup(<LivesIn page={{ from_file: file, round: { at: new Date().toISOString(), is: "same" } }} />);
  expect(fresh.replace(/<[^>]*>/g, "")).toBe("Its file: shop/buying/Tea.md in step, just now");
  expect(renderToStaticMarkup(<LivesIn page={{ from_file: null, round: { at: before(1), is: "same" } }} />)).toBe("");
});
