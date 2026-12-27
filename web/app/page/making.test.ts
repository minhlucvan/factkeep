import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { makePage, nameFrom } from "./making.ts";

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
});

test("another no is said, and it does not go on for ever", async () => {
  await expect(makePage(space(["zhu"], "invalid").space, "Zhu", "")).rejects.toThrow("invalid");
  const { act, space: full } = space(["zhu", ...Array.from({ length: 50 }, (_, at) => `zhu-${at + 2}`)]);
  await expect(makePage(full, "Zhu", "")).rejects.toThrow("exists");
  expect(act).toHaveBeenCalledTimes(20);
});
