import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { nameFrom } from "../words.ts";
import { copyPage, keepTyped, makePage } from "./making.ts";

test("the name in the address comes from the title, and is one that the server takes", () => {
  expect(["Opening the shop", "Đường Zoë", "  A/B: 50%  ", "Straße", "茶", "—", "x".repeat(200), `${"a".repeat(59)} b`].map(nameFrom)).toEqual(["opening-the-shop", "duong-zoe", "a-b-50", "strasse", "page", "page", "x".repeat(60), "a".repeat(59)]);
  for (const title of ["constructor", "../x", ".hidden", "-", "a\u202Eb"]) expect(nameFrom(title)).toMatch(/^[a-z0-9][a-z0-9-]*$/);
});

const space = (taken: readonly string[], code = "exists") => {
  const act = vi.fn(async (_: string, body: { key: string; title: string }) => {
    if (taken.includes(body.key)) throw new Refusal(409, { code, message: code });
    return body;
  });
  return { act, space: { act } as unknown as Space };
};

test("a page that is there is never replaced", async () => {
  const { act, space: one } = space(["teas/zhu", "teas/zhu-2"]);
  expect(await makePage(one, "Zhu", "teas")).toEqual({ key: "teas/zhu-3", title: "Zhu" });
  // Without `saw`, the server only makes a new one.
  expect(act.mock.calls.map(([path, body]) => [path, body])).toEqual(["teas/zhu", "teas/zhu-2", "teas/zhu-3"].map((key) => ["/api/page/save", { key, title: "Zhu", left: [] }]));
  expect((await makePage(space([]).space, "Zhu", "")).key).toBe("zhu");
  // The list that it stands in is asked again.
  await makePage(one, "Travel", "policies", ["/v1/trust"]);
  expect(act.mock.lastCall).toEqual(["/api/page/save", { key: "policies/travel", title: "Travel", left: [] }, ["/v1/trust"]]);
});

test("another no is said, and it does not go on for ever", async () => {
  await expect(makePage(space(["zhu"], "invalid").space, "Zhu", "")).rejects.toThrow("invalid");
  const { act, space: full } = space(["zhu", ...Array.from({ length: 50 }, (_, at) => `zhu-${at + 2}`)]);
  await expect(makePage(full, "Zhu", "")).rejects.toThrow("exists");
  expect(act).toHaveBeenCalledTimes(20);
});

test("a copy has the same words under another name, and stands beside the page", async () => {
  const parts = [{ type: "front", attrs: { text: "price: 2" } }, { type: "paragraph", content: [{ type: "text", text: "Mild\u200B" }] }];
  const { act, space: one } = space(["teas/zhu-copy"]);
  Object.assign(one, { asStored: async () => ({ title: "Zhu", doc: { type: "doc", content: parts } }) });
  expect(await copyPage(one, "teas/zhu")).toEqual({ key: "teas/zhu-copy-2", title: "Zhu copy", isLost: false });
  expect(act.mock.lastCall?.[1]).toMatchObject({ left: parts.map((node) => ({ node })) });
  const heading = (text: string) => ({ type: "heading", attrs: { level: 1 }, content: [{ type: "text", text }] });
  Object.assign(one, { asStored: async () => ({ title: "Zhu", doc: { type: "doc", content: [heading("Zhu"), heading("Other")] } }) });
  await copyPage(one, "teas/zhu");
  expect(act.mock.lastCall?.[1]).toMatchObject({ left: [{ node: heading("Zhu copy") }, { node: heading("Other") }] });
  Object.assign(one, { asStored: async () => ({ title: "Zhu" }) });
  await expect(copyPage(one, "teas/zhu")).rejects.toThrow("cannot be copied");
});

test("a copy has a value as one sees it, because it takes no source with it", async () => {
  const { act, space: one } = space([]);
  const bold = { type: "bold" };
  const price = (marks: object[]) => ({ type: "bulletList", content: [{ type: "listItem", content: [{ type: "paragraph", content: [{ type: "text", text: "1.50", marks }] }] }] });
  Object.assign(one, { asStored: async () => ({ title: "Zhu", doc: { type: "doc", content: [price([bold, { type: "value", attrs: { cite: 0, shown: "1.50", stored: "1.20" } }])] } }) });
  expect((await copyPage(one, "teas/zhu")).isLost).toBe(false);
  expect(act.mock.lastCall?.[1]).toMatchObject({ left: [{ node: price([bold]) }] });
  expect(JSON.stringify(act.mock.lastCall)).not.toContain("1.20");
  // Nobody can tell it any more.
  Object.assign(one, { asStored: async () => ({ title: "Zhu", doc: { type: "doc", content: [price([{ type: "value", attrs: { cite: 0, shown: "1.50", stored: "1.50" } }])] } }) });
  expect((await copyPage(one, "teas/zhu")).isLost).toBe(true);
});

/// Scenario: web-kinds: Text in a new page beside its table
test("what was typed for a page that is closed at once is kept, below what stands there", async () => {
  const act = vi.fn(async (_path: string, _body: unknown, _touched: readonly string[]) => ({}));
  const doc = { type: "doc", content: [{ type: "heading" }, { type: "paragraph" }] };
  const one = { act, asStored: async () => ({ version: 3, title: "Untitled", doc }) } as unknown as Space;
  const node = (text: string) => ({ node: { type: "paragraph", content: [{ type: "text", text }] } });
  await keepTyped(one, "varieties/x", " Winter  squash", ["It keeps.", "", "Until March."]);
  expect(act.mock.lastCall?.slice(0, 2)).toEqual(["/api/page/save", { key: "varieties/x", saw: 3, title: "Winter squash", left: [{ same: 0 }, { same: 1 }, node("It keeps."), node("Until March.")] }]);
  await keepTyped(one, "varieties/x", "", ["Only a text"]);
  expect(act.mock.lastCall?.[1]).toMatchObject({ title: "Untitled" });
  // Nothing typed is nothing to keep.
  await keepTyped(one, "varieties/x", " ", [""]);
  expect(act).toHaveBeenCalledTimes(2);
});
