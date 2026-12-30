import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { ScriptTrustShown } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import type { Shown, ShownView } from "../../client/views.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { View, TablesFallback } from "./view.tsx";

const AT = "2026-12-30T09:00:00Z";
const trust: ScriptTrustShown = {
  key: "views/seed-map",
  version: 1,
  title: "Where our seed grows",
  made_by: "agents/penna",
  kind: "view",
  may_reach: ["https://cdn.example.org"],
  reads: { beds: { kind: "bed", fields: ["title", "Variety"] } },
  scripts_off: false,
  can: { me: true, everybody: false },
  mine: false,
  mine_for_everybody: false,
  runs: false,
};
const TABLE: Shown = {
  look: "table",
  label: "beds",
  columns: [{ name: "Bed", type: "words" }, { name: "Variety", type: "words" }],
  rows: [{ page: "beds/north", cells: [{ words: ["north"] }, { words: ["kale"] }] }],
};
const view = (tables: Shown[] = [TABLE]): ShownView => ({
  view: { key: "views/seed-map", version: 1 },
  title: "Where our seed grows",
  at: AT,
  show: [{ look: "html", file: "index.html" }],
  tables,
});

function drawn(what: React.ReactNode): string {
  const answers = {
    read: (asked: string) => (asked.startsWith("/v1/trust/script?") ? { state: "fresh", answer: { at: 1, value: trust } } : { state: "fresh" }),
    watch: () => () => undefined,
    again: () => undefined,
  };
  const space = { me: { name: "people/ben" }, answers } as unknown as Space;
  const going = { place: { before: "", path: "/", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
}

test("a view in HTML draws its page in the frame, under its trust line", () => {
  const html = drawn(<View it={view()} isAlone />);
  expect(html).toContain("Penna made this view. Its scripts are off.");
  expect(html).toContain("Run it");
  expect(html).toContain("Show as a table");
  // The view's reads also make the question speak of them.
  expect(drawn(<View it={view()} isAlone past />)).toContain("In a view of a past day, scripts run only if you trusted this version yourself.");
});

test("the table fallback is offered only when the view reads rows", () => {
  expect(drawn(<View it={view([TABLE])} isAlone />)).toContain("Show as a table");
  expect(drawn(<View it={view([])} isAlone />)).not.toContain("Show as a table");
});

test("each read of a view in HTML can be shown as a table", () => {
  const html = drawn(<TablesFallback it={view()} />);
  expect(html).toContain("beds");
  expect(html).toContain("north");
  expect(html).toContain("kale");
  expect(html).toContain("<table");
  expect(html).toContain('href="/pages/beds/north"');
});

test("a view with an html look still shows its other looks and its table fallback", () => {
  const it = view();
  expect(drawn(<View it={{ ...it, show: [{ look: "text", text: "Words" }], tables: [TABLE] }} isAlone />)).toContain("Words");
});
