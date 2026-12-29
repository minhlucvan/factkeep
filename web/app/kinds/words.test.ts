import { expect, test } from "vitest";

import type { KindProperty } from "../../client/shapes.ts";
import { comesFrom, isKind } from "../words.ts";
import { allowed, changedCheck, doesNow, forARule, fromWords, limitsIn, pagesOf } from "./words.ts";

const has = (own: Partial<KindProperty>): KindProperty => ({ id: "p-1", name: "Plant", field: "plant", type: "words", ...own });
const called = (key: string) => (key === "types/supplier" ? "Supplier" : undefined);

// Scenario: web-kinds: What is allowed stands beside each property
test("what is allowed stands there in plain words", () => {
  expect(allowed(has({ type: "choice", choices: [{ id: "c-1", word: "tomato" }, { id: "c-2", word: "bean" }, { id: "c-3", word: "gone", removed: true }], needed: true }), called)).toBe("tomato, bean · needed");
  expect(allowed(has({ type: "number", min: 0, max: 100 }), called)).toBe("0 to 100");
  expect(allowed(has({ type: "number", min: 0 }), called)).toBe("from 0");
  expect(allowed(has({ type: "number", max: 9 }), called)).toBe("up to 9");
  expect(allowed(has({ type: "page", to: "types/supplier" }), called)).toBe("leads to Supplier");
  // A kind that this person may not see is not named.
  expect(allowed(has({ type: "page", to: "types/secret" }), called)).toBe("Page");
  expect(allowed(has({ type: "date" }), called)).toBe("Day");
});

// Scenario: web-kinds: Limits in words
test("limits are read as people write them", () => {
  expect(limitsIn("0 to 100")).toEqual({ min: 0, max: 100 });
  expect(limitsIn(" -2.5 – 7 ")).toEqual({ min: -2.5, max: 7 });
  expect(limitsIn("from 5")).toEqual({ min: 5 });
  expect(limitsIn("up to 9")).toEqual({ max: 9 });
  expect(limitsIn("  ")).toEqual({});
  for (const wrong of ["many", "9 to 1", "1 to", "0 to 100 kg"]) expect(limitsIn(wrong), wrong).toBeUndefined();
});

// Scenario: web-kinds: A sentence that no program can do yet
test("only a sentence that happens by itself has a switch", () => {
  const one = { id: "s-1", words: "Order again", on: true };
  expect(doesNow({ ...one, stands: "note" })).toEqual({ says: "A note. Nothing happens by itself.", hasSwitch: false });
  expect(doesNow({ ...one, stands: "asked" }).hasSwitch).toBe(false);
  expect(doesNow({ ...one, stands: "waits", rule_says: "When Stock falls below 100, make a task" })).toEqual({ says: "Waits for a yes: When Stock falls below 100, make a task", hasSwitch: false });
  expect(doesNow({ ...one, stands: "counts", rule_says: "Each day" })).toEqual({ says: "Works: Each day", hasSwitch: true });
  expect(doesNow({ ...one, on: false, stands: "counts" }).says).toBe("Off");
  expect(doesNow({ ...one, stands: "counts", locked: true }).hasSwitch).toBe(false);
});

// Scenario: web-kinds: An agent is asked for a rule
test("the question names the words of the sentence as they stand", () => {
  const asked = forARule("types/variety", { id: "s-1", words: "When Stock falls below 100 g, order again" });
  expect(asked).toContain("When Stock falls below 100 g, order again");
  expect(asked).toContain("types/variety");
  expect(asked).toContain("s-1");
});

test("each kind says who brought it", () => {
  expect(fromWords("factkeep")).toBe("Comes with Factkeep");
  expect(fromWords({ plugin: "plugins/calendar" })).toBe("From the plugin Calendar");
  expect(fromWords({ set: "An agency" })).toBe("From the set An agency");
  expect(fromWords({ made: { person: "people/ana" } })).toBe("Made by Ana");
});

test("a kind with Factkeep never says that it has no page", () => {
  expect([pagesOf({ from: "factkeep", pages: 0 }), pagesOf({ from: "factkeep", pages: 2 }), pagesOf({ from: { set: "An agency" }, pages: 0 })]).toEqual(["", "2 pages", "0 pages"]);
});

test("only what stands directly below types is a kind", () => {
  expect(["types/variety", "types", "types/variety/begins", "shop/types/x"].map(isKind)).toEqual([true, false, false, false]);
});

test("a check that was changed after its yes says which one holds", () => {
  const check = { id: "c-1", words: "It ends later.", holds: "{t} >= {f}", says: "Ends >= Begins", stands: "waits" as const };
  expect(changedCheck({ ...check, meanwhile: { words: "It ends later.", says: "Ends > Begins" } })).toBe(
    "“It ends later.” was changed to Ends >= Begins, and waits for a yes. Until then the approved one holds: Ends > Begins.",
  );
  expect(changedCheck({ ...check, rests: { words: "It ends later.", misses: "Begins" } })).toBe(
    "“It ends later.” waits for a yes: Ends >= Begins. Until then it keeps nobody from writing. The check “It ends later.” does nothing now, because Begins is gone or was changed.",
  );
  expect(changedCheck(check), "nobody said yes yet").toBe(`“${check.words}” waits for a yes: ${check.says}. Until then it keeps nobody from writing.`);
  expect(changedCheck({ ...check, stands: "counts" })).toBeUndefined();
});

test("a worked-out property says how its values are made", () => {
  expect(comesFrom(has({ type: "number", unit: "g", says: "Stock * Germination" }))).toBe("Worked out: Stock * Germination · in\u00a0g");
  expect(comesFrom(has({ says: "Ends > Begins" }))).toBe("Worked out: Ends > Begins");
  expect(comesFrom(has({}))).toBeUndefined();
});
