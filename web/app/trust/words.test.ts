import { expect, test } from "vitest";

import type { FixedRule, OpenPolicy, Policy } from "../../client/shapes.ts";
import { addressOf, ALWAYS, approversIn, choicesIn, dayOf, fitting, KINDS, rulesOf, sortedBy, viewOf, waitsFor, wantedIn } from "./words.ts";

const policy = (own: Partial<Policy>): Policy => ({ key: "policies/travel", version: 1, title: "Travel", only_for: [], stands: "now", approved_at: "2026-02-06T09:00:00Z", ...own });
const open = (own: Partial<OpenPolicy>): OpenPolicy => ({ key: "policies/travel", version: 2, title: "Travel", at: "2026-02-06T09:00:00Z", is_newer: true, by: "agents/writer", ...own });

test("each view has only what stands there, and a word that is none shows what holds now", () => {
  const all = [policy({ key: "policies/a" }), policy({ key: "policies/b", stands: "later" }), policy({ key: "policies/c", stands: "ended" })];
  const keys = (view: string) => viewOf(all, view).list.map(({ key }) => key);
  expect([keys(""), keys("later"), keys("ended"), keys("toString")]).toEqual([["policies/a"], ["policies/b"], ["policies/c"], ["policies/a"]]);
});

const some = [
  policy({ key: "policies/a", title: "Travel", only_for: ["sales"], approved_by: "people/ana", until: "2027-06-30" }),
  policy({ key: "policies/b", title: "Gifts", approved_by: "people/ben" }),
  policy({ key: "policies/c", title: "Buying", only_for: ["stock", "sales"], approved_by: "people/ben", until: "2027-01-31" }),
];
const asked = (address: string) => wantedIn(new URLSearchParams(address.split("?")[1]));
const fit = (address: string) => fitting(some, asked(address)).map(({ title }) => title);

test("a filter shows only what fits, and everyone is a choice of its own", () => {
  expect(fit("/trust?for=sales")).toEqual(["Travel", "Buying"]);
  expect(fit("/trust?for=")).toEqual(["Gifts"]);
  expect(fit("/trust?for=sales&by=people/ben")).toEqual(["Buying"]);
  expect(fit("/trust?for=toString")).toEqual([]);
  expect(choicesIn(some)).toEqual({ words: ["", "sales", "stock"], people: ["people/ana", "people/ben"] });
});

test("whoever has no last day stands at the end, both ways", () => {
  expect(fit("/trust?sort=until")).toEqual(["Buying", "Travel", "Gifts"]);
  expect(fit("/trust?sort=until&down=")).toEqual(["Travel", "Buying", "Gifts"]);
  expect(fit("/trust?sort=name")).toEqual(["Buying", "Gifts", "Travel"]);
  expect(fit("/trust?sort=constructor")).toEqual(["Travel", "Gifts", "Buying"]);
});

test("the address keeps all that was asked, and a second press turns the order around", () => {
  for (const address of ["/trust", "/trust?view=later", "/trust?for=", "/trust?view=ended&for=sales&by=people%2Fben&sort=until&down="]) expect(addressOf(asked(address))).toBe(address);
  const once = sortedBy(asked("/trust?for=sales"), "until");
  expect(addressOf(once)).toBe("/trust?for=sales&sort=until");
  expect(addressOf(sortedBy(once, "until"))).toBe("/trust?for=sales&sort=until&down=");
  expect(addressOf(sortedBy(once, "name"))).toBe("/trust?for=sales&sort=name");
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
