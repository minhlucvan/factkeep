import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page, Reviewed } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { Above } from "./above.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const page = (more: object = {}) =>
  ({
    key: "teas/zhu", version: 3, newest: 3, trashed: false, title: "Zhu", standing: "waiting", waits: true, may_approve: true, values: [], moved: [], history: [],
    approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: true, own: false, agents_get: 2 }, ...more,
  }) as unknown as Page;
const review = { version: 3, since: 2, standing: "waiting", blocks: [] } as unknown as Reviewed;
type Own = Parameters<typeof Above>[0];
const drawn = (more: Partial<Own> = {}) =>
  renderToStaticMarkup(
    <GoingContext value={going}>
      <Above page={page()} review={review} me="people/ana" covers={[]} isSeen isCurrent onSeen={() => {}} onGo={() => {}} onStill={() => {}} onRefuse={() => {}} {...more} />
    </GoingContext>,
  );
const button = (html: string, name: string) => new RegExp(`<button([^>]*)>${name}</button>`).exec(html)?.[1];

test("Still right is there for what this person has read, and off for anything else", () => {
  expect(button(drawn(), "Still right")).not.toContain("disabled");
  for (const off of [{ isSeen: false }, { isCurrent: false }, { review: undefined }]) expect(button(drawn(off), "Still right"), JSON.stringify(off)).toContain("disabled");
  expect(drawn({ isSeen: false })).toContain(">I read it</button>");
  expect(drawn()).not.toContain(">I read it</button>");
});

test("what the text does not show has to be opened first", () => {
  const html = drawn({ covers: [{ says: "Links that lead to", names: [{ name: "https://bad.example" }] }] });
  expect(html).toContain(">Look at 2 changes</button>");
  expect(html).toContain("Your yes also covers something that the text does not show.");
  expect(html).not.toContain("Still right");
});

test("the line says which version agents work by", () => {
  const own = (agents_get: number) => page({ approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: false, own: true, agents_get } });
  expect(drawn({ page: own(3) })).toContain("Agents that open the page already read the new version.");
  expect(drawn({ page: own(2) })).toContain("Agents still work by version 2, which you approved.");
});
