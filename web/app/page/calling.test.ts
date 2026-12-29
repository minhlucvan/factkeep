import { expect, test, vi } from "vitest";

import { calling } from "./calling.ts";

/** Lets all that waits go on. */
const rest = () => new Promise((done) => setTimeout(done));

// Scenario: web-kinds: A new page in a table
test("a title that is typed before the page is there is saved when it is", async () => {
  const save = vi.fn(async (_title: string, saw: number) => saw + 1);
  const title = calling(save, () => undefined);
  title.type("Open d");
  title.type("Open day");
  title.now();
  await rest();
  expect(save).not.toHaveBeenCalled();
  title.stands(1);
  title.now();
  await rest();
  expect(save.mock.calls).toEqual([["Open day", 1]]);
  title.now();
  await rest();
  expect(save, "nothing new").toHaveBeenCalledTimes(1);
});

test("two titles go one after the other, each after the version that the last one made", async () => {
  const save = vi.fn(async (_title: string, saw: number) => (await rest(), saw + 1));
  const title = calling(save, () => undefined);
  title.stands(1);
  title.type("Open");
  title.now();
  title.type("Open day");
  title.now();
  await rest();
  await rest();
  await rest();
  expect(save.mock.calls).toEqual([["Open", 1], ["Open day", 2]]);
});

test("an empty title is none, and one that was refused is told and can go again", async () => {
  const told = vi.fn();
  const save = vi.fn(async (_title: string, saw: number) => {
    if (save.mock.calls.length === 1) throw new Error("away");
    return saw + 1;
  });
  const title = calling(save, told);
  title.stands(1);
  title.type("  ");
  title.now();
  await rest();
  expect(save).not.toHaveBeenCalled();
  title.type(" Open   day ");
  title.now();
  await rest();
  expect(told).toHaveBeenCalledTimes(1);
  title.now();
  await rest();
  expect(save.mock.calls.map(([words]) => words)).toEqual(["Open day", "Open day"]);
});
