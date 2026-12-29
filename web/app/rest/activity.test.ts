import { expect, test } from "vitest";

import type { ChangedThing } from "../../client/shapes.ts";
import { did } from "./activity.ts";

const one = (own: Partial<ChangedThing>): ChangedThing => ({ key: "teas/zhu", version: 1, commit: 1, status: "proposed", at: "2026-02-06T09:00:00Z", by: { agent: "agents/writer" }, is: "artifact", title: "Zhu", ...own });
const says = (own: Partial<ChangedThing>) => {
  const { who, act, name, to } = did(one(own));
  return [`${who} ${act} ${name}`, to];
};

test("each thing says who did what last, and leads there", () => {
  expect(says({})).toEqual(["writer made Zhu", "/w/teas/zhu"]);
  expect(says({ version: 4, by: { person: "people/ana" } })).toEqual(["Ana wrote version 4 of Zhu", "/w/teas/zhu"]);
  expect(says({ is: "fact", title: undefined })).toEqual(["writer made Zhu", "/w/teas/zhu"]);
  expect(says({ title: null })).toEqual(["writer made Zhu", "/w/teas/zhu"]);
  expect(says({ is: "task", key: "sys/tasks/a/b", title: "Sum", state: "claimed" })).toEqual(["writer claimed Sum", "/t/a/b"]);
  expect(says({ is: "task", key: "sys/tasks/a", title: "Sum", state: "waiting" })[0]).toBe("writer asks a person about Sum");
  expect(says({ by: {} })[0]).toBe("someone made Zhu");
});

test("a decision is about a version of something else", () => {
  const of = { key: "teas/zhu", version: 2 };
  expect(says({ is: "review", key: "sys/reviews/x", act: "approve", of, title: undefined })).toEqual(["writer approved Zhu, version 2", "/w/teas/zhu?v=2"]);
  expect(says({ is: "review", key: "sys/reviews/x", act: "comment", of, title: undefined })[0]).toBe("writer commented on Zhu, version 2");
  expect(says({ is: "review", key: "sys/reviews/x", act: "comment", version: 2, of, title: undefined })[0]).toBe("writer settled a comment on Zhu, version 2");
  // What it was about cannot be read.
  expect(says({ is: "review", key: "sys/reviews/x", act: "approve", of: null, title: undefined })[0]).toBe("writer made a decision");
});

/// Scenario: web-frame: No raw key in the words of the app
test("nobody reads an address that the program made for itself", () => {
  expect(says({ is: "review", key: "sys/reviews/x", act: "approve", of: { key: "sys/steps/f9ab-1", version: 2 }, title: undefined })[0]).toBe("writer approved the steps of a page, version 2");
  expect(says({ key: "sys/runs/7f3a", is: "fact", title: undefined })[0]).toBe("writer made a work");
  expect(says({ key: "sys/tallies/7f3a", is: "fact", title: "sys/tallies/7f3a" })[0]).toBe("writer made something that the program keeps for itself");
});

test("what a mandate said is told with the page that it is about", () => {
  expect(says({ key: "sys/reviews/germination/autumn-king/ruling", is: "fact", title: undefined, version: 2 })).toEqual(["writer asked a mandate about Autumn king", "/w/germination/autumn-king"]);
});
