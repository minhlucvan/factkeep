import { expect, test } from "vitest";

import type { MandateLine, MandateSays } from "../../client/shapes.ts";
import { asTree, inGroups, limitsOf, changeOf, originOf, readTerm, termsOf, wasIn } from "./terms.ts";

const SAYS: MandateSays = { until: "2026-06-30", covers: { scope: "shop/market", from: ["agents/reader"] }, per_day: 20, sample: 5, corrections: { allowed: 2, of_last: 50 }, check: [{ rule: "moves-at-most", percent: 20 }, { rule: "new-only" }] };
const said = (says: MandateSays) => termsOf(says).map(({ name, words }) => `${name}: ${words}`);
const line = (mandate: string, own: Partial<MandateLine> = {}): MandateLine => ({ mandate, title: mandate, approved: 1, over: false, today: 0, accepted: 0, stopped: 0, corrected: 0, of_last: 0, ...own });

test("each property is one line in plain words", () => {
  expect(said(SAYS)).toEqual([
    "Where: Market",
    "Who: reader",
    "Until: 30 Jun 2026",
    "Changes a day: at most 20",
    "Changes only a little: by at most 20 percent, up or down",
    "Also what people wrote: No",
    "For you to check: 5 of 100, if you like",
    "Pauses by itself: after 3 corrections among the last 50",
  ]);
  expect(said({ until: "2026-06-30", covers: { from: ["agents"] }, over_people: true }).slice(0, 2)).toEqual(["Where: everything here", "Who: all agents"]);
});

test("a place has its name, and leads there, and two with the same name are told apart", () => {
  const where = (scope: string, called = {}) => termsOf({ ...SAYS, covers: { scope, from: ["agents"] } }, called)[0]!;
  expect(where("notes/suppliers")).toMatchObject({ words: "Suppliers", held: "notes/suppliers", place: "notes/suppliers" });
  expect(where("notes/suppliers", { "notes/suppliers": "Who we buy from" }).words).toBe("Who we buy from");
  expect(termsOf({ until: "2026-06-30", covers: { from: ["agents"] } })[0]!.place).toBeUndefined();
  expect(wasIn(where("notes/suppliers"), where("notes/suppliers"))).toBeUndefined();
  expect(wasIn(where("notes/customers"), where("notes/suppliers"))).toBe("Suppliers");
  // A yes to another place may never look like a yes to the same one.
  expect(wasIn(where("old/suppliers"), where("notes/suppliers"))).toBe("Suppliers (notes/suppliers)");
});

test("what someone typed becomes the change, and nothing else goes along", () => {
  const put = (id: string, typed: string) => readTerm(SAYS, id, typed);
  expect(changeOf(SAYS, {})).toEqual({});
  expect(changeOf(SAYS, { per_day: put("per_day", " 50 "), until: put("until", "2026-07-31") })).toEqual({ per_day: 50, until: "2026-07-31" });
  // Both stand in `covers`, so each change has to carry the other half.
  expect(changeOf(SAYS, { who: put("who", "reader, agents/writer") })).toEqual({ covers: { scope: "shop/market", from: ["agents/reader", "agents/writer"] } });
  expect(changeOf(SAYS, { where: put("where", "") })).toEqual({ covers: { from: ["agents/reader"] } });
  expect(changeOf(SAYS, { "check-0": put("check-0", "12.5") })).toEqual({ check: [{ rule: "moves-at-most", percent: 12.5 }, { rule: "new-only" }] });
  expect(changeOf(SAYS, { pauses: put("pauses", "1"), people: put("people", "true") })).toEqual({ corrections: { allowed: 0, of_last: 50 }, over_people: true });
  // Back to what stood there is no change.
  expect(changeOf(SAYS, { per_day: put("per_day", "20") })).toEqual({});
});

test("what cannot be is said before anything is sent", () => {
  for (const [id, typed, why] of [["per_day", "many", "whole number"], ["per_day", "1.5", "whole number"], ["check-0", "-3", "number"], ["until", "", "day"], ["who", " , ", "agent"], ["pauses", "0", "whole number"], ["sample", "101", "100"]] as const) expect(() => readTerm(SAYS, id, typed), `${id} ${typed}`).toThrow(why);
});

test("an inner one stands below the one around it, and those of a plugin together", () => {
  const plugin = { key: "shop/plugins/feeds", version: 3 };
  const all = [line("mandates/tea"), line("mandates/prices/tea/oolong"), line("mandates/feed-b", { plugin }), line("mandates/prices"), line("mandates/new/one"), line("mandates/feed-a", { plugin }), line("mandates/prices/tea")];
  expect(asTree(all).map(({ one, deep }) => `${deep} ${one.mandate}`)).toEqual(["0 mandates/new/one", "0 mandates/prices", "1 mandates/prices/tea", "2 mandates/prices/tea/oolong", "0 mandates/tea", "0 mandates/feed-a", "0 mandates/feed-b"]);
  expect(inGroups(all).map(({ plugin, list }) => [plugin?.key, list.length])).toEqual([[undefined, 5], ["shop/plugins/feeds", 2]]);
});

test("where one came from stands beside it", () => {
  const me = "people/ana";
  expect(originOf(line("mandates/a", { plugin: { key: "shop/plugins/price-feeds", version: 3 } }), me)).toBe("from the plugin Price feeds");
  expect(originOf(line("mandates/a", { asked: { by: me, task: "", words: "" } }), me)).toBe("from your sentence");
  expect(originOf(line("mandates/a", { asked: { by: "people/ben", task: "", words: "" } }), me)).toBe("from a sentence of Ben");
  expect(originOf(line("mandates/a", { written_by: "agents/helper" }), me)).toBe("from helper");
  expect(originOf(line("shop/mandates/a", { written_by: me }), me)).toBe("from you, only for Shop");
  expect(originOf(line("mandates/a"), me)).toBe("");
});

test("the limits around an inner one say what they are", () => {
  expect(limitsOf(SAYS)).toBe("At most 20 changes a day, by at most 20 percent, up or down, until 30 Jun 2026");
  expect(limitsOf(undefined)).toBe("Nobody can read it, so it accepts nothing");
});
