import { expect, test } from "vitest";

import { chance } from "./chance.ts";
import { Records } from "./records.ts";

/// Scenario: web-client: An old answer comes late
test("an old answer never replaces a newer one, in 10,000 orders", () => {
  for (let seed = 1; seed <= 10_000; seed++) {
    const below = chance(seed * 7919);
    // What happened on the server: each commit writes a version, says it only, or takes the page away.
    let version = 0;
    const said = Array.from({ length: 6 }, (_, number) => {
      const at = number + 1;
      const kind = (["take", "heard", "gone"] as const)[number === 0 ? 0 : below(3)]!;
      if (kind !== "gone") version++;
      return { kind, at, version };
    });
    const newest = said.at(-1)!;
    const records = new Records<string>();
    let [highest, told, before] = [0, 0, ""];
    records.watch("tea", () => told++);
    while (said.length > 0) {
      // Some answers come twice.
      const index = below(said.length);
      const one = below(4) === 0 ? said[index]! : said.splice(index, 1)[0]!;
      const toldBefore = told;
      if (one.kind === "take") records.take({ id: "tea", version: one.version, at: one.at, value: `text ${one.version}` });
      else if (one.kind === "heard") records.heard("tea", one.version, one.at);
      else records.gone("tea", one.at);
      highest = Math.max(highest, one.at);
      const now = records.read("tea");
      if (now.state === "fresh") expect(now.value).toBe(`text ${now.version}`);
      if (one.at < highest && now.state === "fresh") expect(now.version).toBeGreaterThanOrEqual(one.version);
      const shown = JSON.stringify(now);
      if (shown !== before) expect(told, `${seed}: ${before} became ${shown}`).toBeGreaterThan(toldBefore);
      before = shown;
    }
    const last = records.read("tea");
    if (newest.kind === "gone") expect(last.state).toBe("gone");
    if (newest.kind === "heard") expect(last).toMatchObject({ state: "behind", version: newest.version });
    if (newest.kind === "take") expect(last).toMatchObject({ state: "fresh", version: newest.version });
  }
});

test("a version never changes, and an older one can still be read", () => {
  const records = new Records<string>();
  records.take({ id: "tea", version: 1, at: 3, value: "one" });
  records.take({ id: "tea", version: 2, at: 5, value: "two" });
  records.take({ id: "tea", version: 1, at: 9, value: "another one" });
  expect(records.at("tea", 1)).toBe("one");
});

test("a long day fills no memory, and forgets no newer version", () => {
  const records = new Records<string>(10);
  records.watch("in sight", () => {});
  records.take({ id: "in sight", version: 1, at: 1, value: "seen" });
  records.take({ id: "early", version: 2, at: 2, value: "two" });
  for (let page = 0; page < 50; page++) records.take({ id: `page ${page}`, version: 1, at: 3, value: "x" });
  expect(records.at("in sight", 1)).toBe("seen");
  expect(records.at("early", 2)).toBeUndefined();
  records.take({ id: "early", version: 1, at: 1, value: "one" });
  expect(records.read("early")).toEqual({ state: "behind", version: 2, value: "one" });
});

test("after forgetting nothing is known, and who watches hears of it", () => {
  const records = new Records<string>();
  let told = 0;
  records.watch("tea", () => told++);
  records.take({ id: "tea", version: 1, at: 1, value: "one" });
  records.forget();
  expect(told).toBe(2);
  expect(records.read("tea")).toEqual({ state: "unknown" });
  expect(records.at("tea", 1)).toBeUndefined();
});
