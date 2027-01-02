import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Column, KindShown, RowOf } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import type { View } from "../../views/view.ts";
import { belowOf, KINDS } from "../questions.ts";
import { type Going, GoingContext, OpeningContext, type Opening, SpaceContext, TellingContext } from "../using.tsx";
import type { Rows } from "./asked.ts";
import { Asked } from "./bar.tsx";
import { Below } from "./folder.tsx";
import { kindIn } from "./new-row.tsx";
import { Pages } from "./pages.tsx";

const columns: Column[] = [
  { name: "germination", id: "g", called: "germination", kind: "number" },
  { name: "stock_g", id: "s", called: "Grams left", kind: "number" },
  { name: "sort", id: "k", called: "sort", kind: "words" },
];
const krim = { key: "varieties/krim", title: "Black Krim", opens: true, version: 1, by: {}, at: "2026-02-03T09:00:00Z", fields: { germination: "95", stock_g: "86", sort: "tomato" } } as RowOf;
const rows = (layout: View["layout"] = "table", more: object = {}): Rows =>
  ({ all: 1, total: 1, many: 1, month: null, saw: 1, upto: 1, complete: true, writes: true, columns, view: { id: "a", name: "All", layout }, collection: { format: 2, views: [{ id: "a", name: "All", layout }] }, groups: [{ name: null, count: 1, rows: [krim] }], ...more }) as Rows;
const kinds = [{ key: "types/task", places: ["jobs"] }, { key: "types/variety", places: ["varieties"] }] as unknown as KindShown[];

const drawn = (it: React.ReactNode, answers: Record<string, unknown> = {}) => {
  const space = { me: { role: "work", name: "people/ana", workspace: "acme" }, answers: { read: (question: string) => (question in answers ? { answer: { value: answers[question], at: 1 }, state: "fresh" } : {}), watch: () => () => undefined } } as unknown as Space;
  const going = { place: { path: "/pages/varieties", query: new URLSearchParams() }, go: () => undefined, link: (to: string) => ({ href: to, onOpen: () => undefined }) } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{ say: () => undefined, tell: () => undefined }}>
        <OpeningContext value={{} as Opening}>
          <GoingContext value={going}>{it}</GoingContext>
        </OpeningContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();
const list = (value: Rows) => drawn(<Below place="varieties" title="Varieties" query={new URLSearchParams()} />, { [belowOf("varieties")]: value, [KINDS]: { kinds, sets: [], writes: true } });

/// Scenario: web-kinds: A new page in a table
test("a list of pages has New above and below, for whoever may write there", () => {
  const html = list(rows());
  expect([...html.matchAll(/<button[^>]*>([^<]*New)<\/button>/g)].map(([, words]) => words)).toEqual(["New", "+ New"]);
  expect(html.indexOf("+ New"), "below the last row").toBeGreaterThan(html.indexOf("Black Krim"));
  expect(plain(list(rows("table", { writes: false })))).not.toMatch(/\bNew\b/);
});

/// Scenario: web-kinds: A new page in a table
test("the new page is of the kind that its place gives", () => {
  expect(kindIn(kinds, "varieties")).toBe("types/variety");
  expect(kindIn(kinds, "notes"), "no kind there").toBe("page");
  // The page of a kind lists its pages, and a new one there is one of them.
});

/// Scenario: web-kinds: A number on a card
test("a number on a card and in a line has the name of its property, and words stand alone", () => {
  for (const layout of ["gallery", "list"] as const) {
    const answer = rows(layout);
    const nothing = () => undefined;
    const words = plain(drawn(<Pages title="Varieties" place="varieties" rows={answer} columns={columns} more={nothing} isAsking={false} onPut={async () => undefined} onEdit={nothing} heading={(_, inside) => inside} onMonth={nothing} />));
    for (const one of ["Germination 95", "Grams left 86"]) expect(words, layout).toContain(one);
    expect(words, layout).not.toContain("Sort tomato");
  }
});

/// Scenario: web-kinds: A view that everybody gets
test("who changes a view for everybody reads that, and who changes it for themself too", () => {
  const view: View = { id: "a", name: "All", layout: "table", only: { all: [{ property: "g", test: "under", value: "90" }] } };
  const nothing = () => undefined;
  const says = (more: { isChanged: boolean; isKept: boolean }, shown = view) => plain(drawn(<Asked view={shown} columns={columns} onView={nothing} onBack={nothing} {...more} />));
  expect(says({ isChanged: false, isKept: true })).toContain("Everybody sees this view so.");
  expect(says({ isChanged: false, isKept: true }, { id: "a", name: "All", layout: "table" }), "after the last condition is gone").toContain("Everybody sees this view so.");
  expect(says({ isChanged: true, isKept: false })).toMatch(/Only you see this view\. Undo the changes/);
  expect(says({ isChanged: false, isKept: false }), "nobody changed it just now").not.toMatch(/Everybody|Only you/);
});
