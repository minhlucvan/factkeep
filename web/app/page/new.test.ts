import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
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

test("a collection has its view from the beginning", async () => {
  const { act, space: one } = space();
  const { key } = await beginPage(one, "collection", "shop", day);
  const [page, views] = sent(act);
  expect(saysOf(page?.[1])).toContain("icon: sheet\\ncolor: teal");
  expect(views).toEqual(["/v1/do/collection.change", { in: key, what: { views: [{ id: "", name: "Table", layout: "table" }] } }]);
  // The page is there, so it opens, and the reason is told.
  const broken = await beginPage(space("/v1/do/collection.change").space, "collection", "shop", day);
  expect([broken.key.startsWith("shop/"), broken.why]).toEqual([true, new Error("no")]);
});

test("the window has these in the order of the design", () => {
  expect(Object.keys(KINDS)).toEqual(["page", "meeting", "decision", "how", "collection"]);
});

/// Scenario: web-pages: Kinds are the templates
test("a page of a kind gets its text and its sign from the server, and another name if this one is taken", async () => {
  const act = vi.fn(async (_path: string, body: { key: string }) => {
    if (act.mock.calls.length === 1) throw new Refusal(409, { code: "exists", message: "there is already a page" });
    return { key: body.key, version: 1 };
  });
  const { key } = await beginPage({ act } as unknown as Space, "types/meeting", "shop", day);
  expect(act.mock.calls.map(([path, body]) => [path, body])).toEqual([
    ["/v1/do/page.begin", { key: expect.stringMatching(/^shop\/untitled-[a-z0-9]{6}$/), title: "Untitled", kind: "types/meeting" }],
    ["/v1/do/page.begin", { key, title: "Untitled", kind: "types/meeting" }],
  ]);
  expect(key).toMatch(/-2$/);
  expect(wasBegun(key)).toBe(true);
});

test("a page for tasks shows its own", async () => {
  const { act, space: one } = space();
  await beginPage(one, "tasks", "shop", day);
  const [page] = sent(act);
  expect(saysOf(page?.[1])).toContain("icon: list\\ncolor: pink");
  expect(page?.[1]).toMatchObject({ left: [{}, { node: { type: "part", attrs: { show: "tasks", to: "#", title: "Tasks" } } }] });
});
