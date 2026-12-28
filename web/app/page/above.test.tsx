import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page, Policy, Reviewed } from "../../client/shapes.ts";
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

const policy: Policy = { key: "policies/travel", version: 2, title: "Travel", only_for: [], stands: "now", approved_by: "people/ana", approved_at: "2026-12-01T10:00:00Z", newer_waits: true };
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "");
const HOLDS = "Until a person says yes, the version that Ana approved holds.";

test("a policy says that the approved version still holds", () => {
  const yes = { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: true, own: false, agents_get: 2 };
  const of = (more: object, review: object = {}, me = "people/ben") => plain(drawn({ page: page({ key: "policies/travel", ...more }), policy, me, review: { version: 3, since: 2, standing: "waiting", blocks: [], ...review } as unknown as Reviewed }));
  expect(of({}), "look again").toContain(HOLDS);
  expect(of({ approved: { ...yes, look: false } }), "waits").toContain(HOLDS);
  const own = of({ approved: { ...yes, look: false, own: true } }, {}, "people/ana");
  expect(own).toContain("Until a person says yes, the version that you approved holds.");
  expect(own).not.toContain("Agents ");
  const no = of({ standing: "refused", waits: false, approved: { ...yes, look: false } }, { decision: { act: "refuse", by: "people/ben" } }, "people/cy");
  expect(no).toContain("Ben said no to this version. The version that Ana approved still holds.");
});

test("a policy whose approved version stands there says nothing of another one", () => {
  const moved = page({ key: "policies/travel", version: 2, newest: 2, moved: [{ key: "teas/zhu", version: 2 }] });
  expect(plain(drawn({ page: moved, policy, review: { version: 2, blocks: [] } as unknown as Reviewed }))).not.toContain("holds");
  expect(plain(drawn()), "no policy").not.toContain("holds");
});
