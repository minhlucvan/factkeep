import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Ruled } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { ByMandate } from "./yes.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const words = (ruling: Ruled) => renderToStaticMarkup(<GoingContext value={going}><ByMandate ruling={ruling} /></GoingContext>).replaceAll(/<[^>]+>/g, "");
const ruling = (more: Partial<Ruled> = {}): Ruled => ({ mandate: { key: "sys/mandates/new-pages", version: 2 }, given_by: "people/ana", accepted: true, ...more });

test("what a mandate accepted names it, and who gave it", () => {
  const shown = words(ruling({ checks: [{ check: "moves-at-most", says: "not_sure", why: "5 per cent" }] }));
  expect(shown).toContain("Accepted under New pages, version 2, given by Ana.");
  expect(shown).toContain("moves-at-most: not sure, 5 per cent");
});

test("a mandate is called by its title", () => {
  const html = renderToStaticMarkup(<GoingContext value={going}><ByMandate ruling={ruling()} called={{ "sys/mandates/new-pages": "Pages from Harbour Roast" }} /></GoingContext>);
  expect(html).toContain("<bdi>Pages from Harbour Roast</bdi>");
});

test("what it left to a person says why, for each mandate", () => {
  const also = [{ mandate: { key: "sys/mandates/only-new", version: 1 }, stopped: { why: "the day is full" } }];
  const shown = words(ruling({ accepted: false, stopped: { why: "it replaces version 1" }, also }));
  expect(shown).toContain("New pages, version 2, given by Ana, covers this and left it to a person: it replaces version 1");
  expect(shown).toContain("Only new left it to a person too: the day is full");
});
