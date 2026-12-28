import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { beginPage, KINDS, wasBegun } from "./making.ts";

const day = new Date("2026-02-06T09:00:00");
const space = (fails = "") => {
  const act = vi.fn(async (path: string, body: unknown) => {
    if (path === fails) throw new Error("no");
    return body;
  });
  return { act, space: { act } as unknown as Space };
};
const sent = (act: ReturnType<typeof space>["act"]) => act.mock.calls.map(([path, body]) => [path, body] as [string, Record<string, unknown>]);
const saysOf = (body: Record<string, unknown> | undefined) => JSON.stringify(body?.["left"]);

// Scenario: web-pages: An empty page opens at once
test("an empty page is there with one press, and nobody is asked for a name", async () => {
  const { act, space: one } = space();
  const { key } = await beginPage(one, "page", "shop", day);
  expect(key).toMatch(/^shop\/untitled-[a-z0-9]{6}$/);
  expect(sent(act)).toEqual([["/api/page/save", { key, title: "Untitled", left: [] }]]);
  // Whoever comes to it writes its title first, and only this once.
  expect([wasBegun("shop"), wasBegun(key), wasBegun(key)]).toEqual([false, true, false]);
  expect((await beginPage(one, "page", "", day)).key).toMatch(/^untitled-/);
});

test("a template brings its sign and its headings, and notes of a meeting the day", async () => {
  const { act, space: one } = space();
  for (const kind of ["decision", "how", "meeting"] as const) await beginPage(one, kind, "shop", day);
  const [decision, how, meeting] = sent(act).map(([, body]) => saysOf(body));
  for (const words of ["icon: bulb\\ncolor: yellow", "What we decided", "Why", "What would change our mind"]) expect(decision).toContain(words);
  for (const words of ["icon: book\\ncolor: blue", "When you need this", "note|blue", "orderedList", "What often goes wrong"]) expect(how).toContain(words);
  for (const words of ["icon: people\\ncolor: teal\\nDate: 2026-02-06", "What we talked about", "bulletList"]) expect(meeting).toContain(words);
});

test("a collection and a place for files have their views from the beginning", async () => {
  const { act, space: one } = space();
  const { key } = await beginPage(one, "collection", "shop", day);
  await beginPage(one, "drive", "shop", day);
  const [page, views, files, both] = sent(act);
  expect(saysOf(page?.[1])).toContain("icon: sheet\\ncolor: teal");
  expect(views).toEqual(["/v1/do/collection.change", { in: key, what: { views: [{ id: "", name: "Table", layout: "table" }] } }]);
  expect(files?.[1]).toMatchObject({ key: "shop/files", title: "Files" });
  expect((both?.[1]["what"] as { views: { name: string; layout: string }[] }).views.map(({ name, layout }) => [name, layout])).toEqual([["Previews", "gallery"], ["List", "table"]]);
  // The page is there, so it opens, and the reason is told.
  const broken = await beginPage(space("/v1/do/collection.change").space, "collection", "shop", day);
  expect([broken.key.startsWith("shop/"), broken.why]).toEqual([true, new Error("no")]);
});

test("the menu has the entries of the design in its order", () => {
  expect(Object.keys(KINDS)).toEqual(["page", "collection", "drive", "decision", "how", "meeting"]);
});
