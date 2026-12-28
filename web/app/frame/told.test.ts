import { expect, test } from "vitest";

import { toldOf } from "./told.ts";

test("a version from a folder names the folder, and whose program brought it, and nobody as its writer", () => {
  const by = { person: "people/di", session: "sync" };
  expect(toldOf({ from: 1, by, folder: "sys/folders/shop" })).toEqual({ what: "Came from the folder", folder: "shop", beside: "brought by the program of Di" });
  expect(toldOf({ from: 3, by: { agent: "agents/writer" }, folder: "sys/folders/shop" })).toEqual({ what: "Changed in the folder", folder: "shop", beside: "brought by the program of writer" });
  expect(toldOf({ from: 3, by: {}, folder: "sys/folders/shop" }).beside).toBe("");
});

test("any other version says who made it", () => {
  expect(toldOf({ from: 1, by: { person: "people/di" } })).toEqual({ what: "Di made the page", beside: "" });
  expect(toldOf({ from: 2, by: { person: "people/di", agent: "agents/writer" } })).toEqual({ what: "writer (agent) changed the page", beside: "", agent: "agents/writer" });
  expect(toldOf({ from: 2, by: {} }).what).toBe("someone changed the page");
});

test("an agent has its mark, and says its name for programs", () => {
  expect(toldOf({ from: 1, by: { agent: "agents/ana", person: "people/di" } })).toEqual({ what: "ana (agent) made the page", beside: "", agent: "agents/ana" });
  expect(toldOf({ from: 1, by: { person: "people/ana" } })).toEqual({ what: "Ana made the page", beside: "" });
});
