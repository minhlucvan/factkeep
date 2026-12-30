import { expect, test } from "vitest";

import type { Change } from "../keys.ts";
import { changeAll } from "./again.ts";

const stock: Change = { is: "set", name: "stock", called: "Stock", held: "40", words: "40" };

/** A space with some pages, each with what it holds. Gives what was sent. */
function space(held: Record<string, string>, fails = "") {
  const sent: unknown[] = [];
  const act = async (path: string, body: { key: string; to?: string; now?: string }) => {
    if (body.key === fails) throw new Error("no");
    sent.push([path.split("/").at(-1), body]);
    if (body.now !== undefined) held[body.key] = body.now;
    return { key: body.to, needs_yes: [] };
  };
  const asStored = async (key: string) => ({ properties: { list: key in held ? [{ name: "stock", held: held[key] }] : [] } });
  const went: string[] = [];
  return { sent, went, doing: { space: { act, asStored } as never, follow: (from: string, to: string) => void went.push(`${from} ${to}`) } };
}

/// Scenario: keyboard: One property on several pages
test("the same value on another page counts from what stands there, and can be taken back", async () => {
  const { sent, doing } = space({ "shop/tea": "61" });
  const done = await changeAll(doing, stock, new Map([["shop/tea", "Tea"]]));
  expect(sent).toEqual([["page.set", { key: "shop/tea", in: "shop", name: "stock", was: "61", now: "40" }]]);
  expect(done).toMatchObject({ count: 1, says: "Stock of Tea is 40 now." });
  await done.undo!();
  expect(sent[1]).toEqual(["page.set", { key: "shop/tea", in: "shop", name: "stock", was: "40", now: "61" }]);
});

test("a page that has it already gets no version, and one without the property gets it", async () => {
  const { sent, doing } = space({ "shop/tea": "40" });
  expect(await changeAll(doing, stock, new Map([["shop/tea", "Tea"]]))).toEqual({ count: 0, says: "Tea has this already." });
  const both = await changeAll(doing, stock, new Map([["shop/tea", "Tea"], ["cup", "Cup"]]));
  expect(both).toMatchObject({ count: 1, says: "Stock of 1 page is 40 now." });
  expect(sent).toEqual([["page.set", { key: "cup", name: "stock", was: null, now: "40" }]]);
});

test("a move goes to the same place, and what was done before a fault is said and can be taken back", async () => {
  const { sent, went, doing } = space({}, "shop/cup");
  const done = await changeAll(doing, { is: "move", to: "archive", name: "Archive" }, new Map([["shop/tea", "Tea"], ["shop/cup", "Cup"], ["shop/jug", "Jug"]]));
  expect(sent).toEqual([["place.move", { key: "shop/tea", to: "archive/tea" }]]);
  expect(went).toEqual(["shop/tea archive/tea"]);
  expect(done.count).toBe(1);
  expect(done.why).toBeInstanceOf(Error);
  await done.undo!();
  expect(sent[1]).toEqual(["place.move", { key: "archive/tea", to: "shop/tea" }]);
});
