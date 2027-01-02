import { expect, test } from "vitest";

import type { RowOf, RunLine } from "../../client/shapes.ts";
import { lookOfResult, placesFor } from "./places.ts";

const row = (key: string, title: string, more: Partial<RowOf> = {}): RowOf => ({ key, title, opens: true, version: 1, by: {}, at: "", fields: {}, ...more });
const work = (key: string): RunLine => ({ run: `sys/runs/${key}`, playbook: { key: "sys/steps/f1", version: 1 }, scope: "website", stage: "going", started_by: "people/ana", started_at: "", work: { page: { key, version: 1 }, title: key, stage: "running" } });

/// Scenario: web-pages: A place deep down is there at once
test("every page can take a result, but not what lists work, people, agents, days and skills", () => {
  const rows = [
    row("website", "Our website"),
    row("website/news", "News", { icon: "flag" }),
    row("website/news/2026", "Year 2026"),
    row("website/releases", "Releases"),
    row("website/releases/13", "Release 13"),
    row("website/releases/13/notes", "Notes"),
    ...["agents/writer", "people/ana", "skills/reading", "journal/2026-02-06", "people/ana/today", "mandates/tea"].map((key) => row(key, key)),
    row("website/picture", "Poster", { opens: false }),
  ];
  const all = placesFor(rows, [work("website/releases/13")], "website/news/2026");
  expect(all.map(({ name, says, isChosen }) => [name, says, isChosen])).toEqual([["Our website", "Space", false], ["News", "Our website", false], ["Year 2026", "Our website", true]]);
  expect(all[1]).toMatchObject({ id: "page website/news", look: { sign: "flag" } });
  // The first place can be a folder without a page.
  expect(placesFor([row("my-shop/news", "News")], [], undefined)[0]?.says).toBe("My shop");
});

test("the sign of a result says what it is, and a colour is never made up from its address", () => {
  expect(lookOfResult("sys/drafts/x/step-1/1")).toEqual({ sign: "doc", tone: "grey" });
  expect(lookOfResult("sys/drafts/x/step-1/2")).toEqual(lookOfResult("sys/drafts/x/step-1/1"));
  expect(lookOfResult("news/x", { table: true })).toEqual({ sign: "sheet", tone: "teal" });
  expect(lookOfResult("news/x", { icon: "pic" })).toEqual({ sign: "pic", tone: "yellow" });
  expect(lookOfResult("news/x", { icon: "leaf", color: "green" })).toEqual({ sign: "leaf", tone: "green" });
});
