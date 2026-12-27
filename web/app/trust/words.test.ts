import { expect, test } from "vitest";

import type { FixedRule, OpenPolicy, Policy } from "../../client/shapes.ts";
import { ALWAYS, approversIn, dayOf, KINDS, rulesOf, viewOf, waitsFor } from "./words.ts";

const policy = (own: Partial<Policy>): Policy => ({ key: "policies/travel", version: 1, title: "Travel", only_for: [], stands: "now", approved_at: "2026-02-06T09:00:00Z", ...own });
const open = (own: Partial<OpenPolicy>): OpenPolicy => ({ key: "policies/travel", version: 2, title: "Travel", at: "2026-02-06T09:00:00Z", is_newer: true, by: "agents/writer", ...own });

test("each view has only what stands there, and a word that is none shows what holds now", () => {
  const all = [policy({ key: "policies/a" }), policy({ key: "policies/b", stands: "later" }), policy({ key: "policies/c", stands: "ended" })];
  const keys = (view: string) => viewOf(all, view).list.map(({ key }) => key);
  expect([keys(""), keys("later"), keys("ended"), keys("toString")]).toEqual([["policies/a"], ["policies/b"], ["policies/c"], ["policies/a"]]);
});

test("a day that nobody can read is said, and one that is not there is not", () => {
  expect(dayOf(policy({ until: "2026-03-01" }), "last")).toBe("1 Mar 2026");
  expect(dayOf(policy({}), "last")).toBe("");
  expect(dayOf(policy({ unclear: ["until"] }), "last")).toBe("Its last day cannot be read");
  expect(dayOf(policy({ unclear: [`from`] }), "first")).toBe("Its first day cannot be read");
});

test("who waits for what is one sentence", () => {
  expect(waitsFor(open({}), "people/ana")).toBe("writer suggests a newer version of this policy");
  expect(waitsFor(open({ is_newer: false }), "people/ana")).toBe("writer suggests this policy");
  expect(waitsFor(open({ by: "people/ana" }), "people/ana")).toBe("You suggest a newer version of this policy");
  expect(waitsFor(open({ trashed: true }), "people/ana")).toBe("writer wants this policy in the trash");
  const { by: _, ...unnamed } = open({});
  expect(waitsFor(unnamed, "people/ana")).toBe("Someone suggests a newer version of this policy");
});

test("every kind of rule has a line, and the one sentence speaks of each", () => {
  const about = ["rules", "agents", "rights", "decided", "waits"] as const;
  expect(KINDS.map((kind) => kind.about)).toEqual(about);
  for (const { about, inShort } of KINDS) expect(ALWAYS.toLowerCase(), about).toContain(inShort);
  expect(ALWAYS).not.toMatch(/mandate/i);
});

test("a rule says who may, and a kind without rules has no line", () => {
  const rules: FixedRule[] = [
    { about: "waits", words: "skipping a step", needs: "a person who may approve" },
    { about: "rights", words: "letting a computer in", needs: "a person with their own key, for themselves" },
  ];
  expect(rulesOf(rules).map(({ about, lines }) => [about, lines])).toEqual([
    ["rights", ["Letting a computer in needs a person with their own key, for themselves."]],
    ["waits", ["Skipping a step needs a person who may approve."]],
  ]);
});

test("a kind of rule that is newer than the page is shown all the same", () => {
  const rules = [{ about: "mandates", words: "giving a mandate", needs: "a person who may approve" }] as unknown as FixedRule[];
  expect(rulesOf(rules)).toMatchObject([{ name: "More", lines: ["Giving a mandate needs a person who may approve."] }]);
});

test("those who may approve are named", () => {
  expect(approversIn([])).toBe("Nobody may approve in this space.");
  expect(approversIn(["people/ana"])).toBe("Ana may approve in this space.");
  expect(approversIn(["people/ana", "people/ben"])).toBe("Ana and Ben may approve in this space.");
  expect(approversIn(["a", "b", "c", "d", "e", "f", "g"].map((one) => `people/${one}`))).toBe("A, B, C, D, E and 2 more may approve in this space.");
});
