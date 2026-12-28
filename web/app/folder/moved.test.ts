import { expect, test } from "vitest";

import type { NewValue } from "../../client/shapes.ts";
import { toldOf } from "./moved.ts";

const NOW = Date.parse("2026-03-05T12:00:00Z");
const value = (more: Partial<NewValue> = {}): NewValue => ({ cite: 0, key: "products/milk", title: "Milk", name: "Price", was: "3.20", now: "3.40", by: { person: "people/ben" }, at: "2026-03-05T10:00:00Z", ...more });

test("a value that moved says what it is, what it was, and who changed it and when", () => {
  expect(toldOf(value(), NOW)).toEqual({ of: "Price of Milk", was: "Was 3.20. Changed 2 h ago by Ben.", open: "Open Milk" });
  expect(toldOf(value({ name: null, title: null }), NOW)).toMatchObject({ of: "Milk", open: "Open Milk" });
  expect(toldOf(value({ by: { person: "people/ben", agent: "agents/buyer" } }), NOW).was).toBe("Was 3.20. Changed 2 h ago by buyer.");
  expect(toldOf(value({ folder: "sys/folders/shop" }), NOW).was, "nobody knows who changed a file").toBe("Was 3.20. Changed 2 h ago by the folder shop.");
});

test("it does not say more than anybody knows", () => {
  expect(toldOf(value({ now: null, by: null, at: null }), NOW).was).toBe("Nobody can tell what these words say now.");
  expect(toldOf(value({ by: null }), NOW).was).toBe("Was 3.20. Changed 2 h ago.");
});
