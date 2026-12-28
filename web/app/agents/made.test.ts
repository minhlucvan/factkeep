import { expect, test } from "vitest";

import type { JournalEntry } from "../../client/shapes.ts";
import { madeIn, withoutWho } from "./made.ts";

const act = (more: Partial<JournalEntry>): JournalEntry => ({ at: "2026-01-05T09:00:00Z", by: "agents/writer", act: "did", title: "Poster", ...more });

test("what an agent made stands once, with the place where it lies", () => {
  const made = madeIn([
    act({ at: "2026-01-07T09:00:00Z", pages: [{ key: "shop/poster", version: 2 }] }),
    act({ pages: [{ key: "shop/poster", version: 1 }] }),
    act({ title: "Opening hours", pages: [{ key: "hours", version: 1 }] }),
  ]);
  expect(made).toEqual([
    { key: "shop/poster", name: "Poster", to: "/pages/shop/poster", where: "in Shop", at: "2026-01-07T09:00:00Z" },
    { key: "hours", name: "Opening hours", to: "/pages/hours", where: "", at: "2026-01-05T09:00:00Z" },
  ]);
});

test("a result says for which task it was handed in", () => {
  const key = "sys/drafts/line-1";
  const [made] = madeIn([act({ title: "A line", task: "sys/tasks/line", pages: [{ key, version: 1 }], called: { [key]: "Line" } })]);
  expect(made).toMatchObject({ name: "Line", where: "handed in for A line" });
});

test("what it learned, judged, threw away or only carried is nothing that it made", () => {
  const pages = [{ key: "shop/poster", version: 1 }];
  expect(madeIn([act({ act: "learned", pages }), act({ judged: "approved", pages }), act({ trashed: true, pages }), act({ folder: "sys/folders/shop", pages }), act({ pages: [{ key: "sys/tasks/a", version: 1 }] })])).toEqual([]);
});

test("on its own page an act does not say who did it", () => {
  expect(withoutWho(["writer wrote ", { own: "Poster" }], "agents/writer")).toEqual(["Wrote ", { own: "Poster" }]);
  expect(withoutWho(["Brought in 2 pages"], "agents/writer")).toEqual(["Brought in 2 pages"]);
  expect(withoutWho([{ own: "writer wrote" }], "agents/writer")).toEqual([{ own: "writer wrote" }]);
});
