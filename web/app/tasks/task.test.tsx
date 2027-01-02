import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Role, TaskLine, TaskStory } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { Stands } from "./task.tsx";

const ME = "people/ana";
const KEY = "sys/tasks/a";
const at = "2026-02-06T09:00:00Z";
const drawn = (more: Partial<TaskLine>, role: Role = "work") => {
  const line = { key: KEY, version: 1, title: "Order the bags", asked_by: ME, for: ME, changed_at: at, is: "to_do", state: "open", ...more } as TaskLine;
  const task = { title: line.title, goal: line.title, asked_by: line.asked_by, asked_at: at, for: line.for, state: line.state, tries: 0 };
  const story = { line, task, steps: [{ version: 1, at, by: { person: line.asked_by }, state: "open" }], above: [], below: [], beside: [] } as unknown as TaskStory;
  const space = { me: { name: ME, role }, answers: { read: () => ({}), watch: () => () => undefined } } as unknown as Space;
  const going = { place: { path: "/t/a", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const html = renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <Stands story={story} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
  return { says: html.replaceAll(/<[^>]*>/g, " ").replaceAll(/\s+/g, " "), buttons: [...html.matchAll(/<button[^>]*>(.*?)<\/button>/gs)].map(([, inside = ""]) => inside.replaceAll(/<[^>]*>/g, "").trim()) };
};

/// Scenario: tasks-for-people: The own page of a task ends it
test("my own task says that it is mine, and ends with one press", () => {
  const { says, buttons } = drawn({});
  expect(says).toContain("This task is yours.");
  expect(says).not.toContain("takes it");
  expect(buttons).toContain("Done");
  expect(drawn({ state: { claimed: { by: ME, instance: "", until: at } }, is: "in_work" }).buttons, "also once it is begun").toContain("Done");
});

test("the task of an agent or of somebody else waits for them, and has no such button", () => {
  const other = drawn({ for: "agents/writer" });
  expect(other.says).toContain("It waits until writer takes it.");
  expect(other.buttons).not.toContain("Done");
  expect(drawn({ for: "people/ben" }).buttons).not.toContain("Done");
  expect(drawn({}, "read").buttons, "a reader changes nothing").not.toContain("Done");
  expect(drawn({ state: "done", is: "done" }).buttons).not.toContain("Done");
  expect(drawn({ state: "done", is: "waits", decide: [{ key: "teas/zhu", version: 1 }] }).buttons).not.toContain("Done");
});
