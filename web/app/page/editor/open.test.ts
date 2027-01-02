import { expect, test, vi } from "vitest";

import type { Space } from "../../../client/space.ts";
import { begunAt, beginHere } from "../begun.ts";
import { noPage } from "../own-text.ts";
import { writingOf } from "./open.ts";

const kept = new Map<string, unknown>();
const spaceWith = (act: (path: string, body: { title?: string }) => Promise<unknown>) => ({ act, keptAt: (id: string) => kept.get(id), keep: (id: string, one: unknown) => void kept.set(id, one) }) as unknown as Space;

/// Scenario: work-pages: Left without a word
test("new work is made with its first word and goes on in the same text", async () => {
  const { key } = beginHere({});
  const act = vi.fn(async (path: string, body: { title?: string }) => (path === "/v1/do/job.begin" ? { task: "sys/tasks/a/job", version: 1, page: { key: "untitled", version: 1 } } : { version: 2, title: body.title, doc: { type: "doc", content: [] } }));
  const space = spaceWith(act);
  const writing = writingOf(space, { key }, noPage(key, "Untitled"));
  // Whoever leaves now made nothing.
  writing.now();
  expect(act).not.toHaveBeenCalled();
  const moved = vi.fn();
  begunAt(key)!.watchers.add(moved);
  writing.entitle("Letter to the schools");
  writing.now();
  await vi.waitFor(() => expect(writing.isSaved).toBe(true));
  expect(act.mock.calls.map(([path, body]) => [path, body])).toEqual([
    ["/v1/do/job.begin", { title: "Untitled", writing: true }],
    ["/api/page/save", { key: "untitled", saw: 1, title: "Letter to the schools", left: [] }],
  ]);
  expect(moved).toHaveBeenCalledOnce();
  writing.entitle("Letter to all schools");
  writing.now();
  await vi.waitFor(() => expect(writing.isSaved).toBe(true));
  expect(act.mock.lastCall?.[1]).toMatchObject({ key: "untitled", saw: 2 });
});

test("words that could not be saved stand there again at the address of the server", async () => {
  const { key } = beginHere({});
  const space = spaceWith(async (path) => {
    if (path === "/v1/do/job.begin") return { task: "sys/tasks/b/job", version: 1, page: { key: "untitled-2", version: 1 } };
    throw new Error("away");
  });
  const writing = writingOf(space, { key }, noPage(key, "Untitled"));
  writing.entitle("A letter");
  writing.now();
  await vi.waitFor(() => expect(writing.told.is).toBe("away"));
  expect(writingOf(space, { key: "untitled-2" }, { ...noPage("untitled-2", "Untitled"), version: 1 })).toBe(writing);
  writing.forget();
});
