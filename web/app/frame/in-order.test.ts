import { expect, test } from "vitest";

import { hasAll, inOrder, type Group } from "./in-order.ts";

const of = (name: string, ...names: string[]): Group => ({ name, names, inside: null });
const order = (words: string, ...groups: Group[]) => inOrder(groups, words).map(({ name }) => name);

/// Scenario: keyboard: A task and an agent are found
test("what has exactly the typed name stands first, whatever it is", () => {
  expect(order("stock", { ...of("Here", "Restock"), does: true }, of("Pages", "Stock"), of("Tasks", "Count the stock"), of("Agents", "stock"))).toEqual(["Pages", "Agents", "Tasks", "Here"]);
});

/// Scenario: keyboard: Renaming a page without knowing its key
test("what one can do stands before the pages if its name begins so, and after them if it only fits", () => {
  const does = { ...of("Here", "Rename"), does: true as const };
  expect(order("ren", does, of("Pages", "Rent of the hall"))).toEqual(["Here", "Pages"]);
  expect(order("title", does, of("Pages", "The title of a book"))).toEqual(["Pages", "Here"]);
  expect(order("", does, of("Pages"))).toEqual(["Here"]);
});

test("each word begins a part of the name", () => {
  expect([hasAll("price-reader", "read"), hasAll("price-reader", "pr re"), hasAll("price-reader", "ice")]).toEqual([true, true, false]);
});
