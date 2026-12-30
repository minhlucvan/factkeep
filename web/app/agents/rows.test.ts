import { expect, test } from "vitest";

import type { TaskLine } from "../../client/shapes.ts";
import { rowOf } from "./rows.ts";

const at = "2026-02-06T09:00:00Z";
const ME = "people/ana";
const line: TaskLine = { key: "sys/tasks/a", version: 1, title: "North", asked_by: ME, for: "agents/writer", changed_at: at, state: "open" };
const claimed = { claimed: { by: "agents/writer", instance: "run-1", until: at } };

test("a row says who works on it, where it may write, and who asked", () => {
  const says = (own: Partial<TaskLine>, agent = "agents/baker") => rowOf({ ...line, ...own }, ME, agent).says;
  expect(says({})).toEqual(["for writer", "asked by you"]);
  expect(says({ for: null, asked_by: "people/cy", scope: "prices/energy" })).toEqual(["for anyone", "in Prices / Energy", "asked by Cy"]);
  expect(says({ for: null, state: claimed })).toEqual(["writer works on it", "asked by you"]);
  // On the page of that agent, its name says nothing new.
  expect(says({}, "agents/writer")).toEqual(["asked by you"]);
  expect(says({ for: null, state: claimed }, "agents/writer")).toEqual(["asked by you"]);
  expect(says({ blocked_by: ["a", "b"] })).toEqual(["for writer", "after 2 tasks", "asked by you"]);
  expect(says({ state: { waiting: "Which money?" } })).toEqual(["for writer", "asked by you"]);
  expect(rowOf({ ...line, state: { waiting: "Which money?" } }, ME, "agents/writer").asks).toBe("Which money?");
  expect(rowOf({ ...line, title: "Mend `core`" }, ME, "agents/writer").name).toBe("Mend `core`");
  expect(rowOf({ ...line, state: "done", decide: [{ key: "a", version: 1 }] }, ME, "agents/writer").label).toEqual({ words: "Needs a yes", tone: "yellow" });
});
