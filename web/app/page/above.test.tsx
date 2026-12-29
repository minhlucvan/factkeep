import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page, Policy, Reviewed } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { Above } from "./above.tsx";
import { mayApprove } from "./says.ts";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const page = (more: object = {}) =>
  ({
    key: "teas/zhu", version: 3, newest: 3, trashed: false, title: "Zhu", standing: "waiting", waits: true, may_approve: true, values: [], moved: [], history: [], by: { person: "people/ben" },
    approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: true, own: false, agents_get: 2 }, ...more,
  }) as unknown as Page;
const review = { version: 3, since: 2, standing: "waiting", blocks: [], moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0 } as unknown as Reviewed;
const NOTHING = { moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0 };
type Own = Parameters<typeof Above>[0];
const drawn = (more: Partial<Own> = {}) =>
  renderToStaticMarkup(
    <GoingContext value={going}>
      <Above page={page()} review={review} me="people/ana" covers={[]} isSeen isCurrent onSeen={() => {}} decides isReady hasRead news={undefined} onYes={() => {}} onRead={() => {}} onStill={() => {}} onRefuse={() => {}} {...more} />
    </GoingContext>,
  );
const button = (html: string, name: string) => new RegExp(`<button([^>]*)>${name}</button>`).exec(html)?.[1];

test("the yes is there for what this person has read, and off for anything else", () => {
  expect(button(drawn(), "Yes, take it")).not.toContain("disabled");
  for (const off of [{ isSeen: false }, { isCurrent: false }, { review: undefined }]) expect(button(drawn(off), "Yes, take it"), JSON.stringify(off)).toContain("disabled");
  expect(drawn({ isSeen: false })).toContain(">I read it</button>");
  expect(drawn()).not.toContain(">I read it</button>");
});

test("what the text does not show has to be opened first", () => {
  const html = drawn({ covers: [{ says: "Links that lead to", names: [{ name: "https://bad.example" }] }] });
  expect(html).toContain(">Look at 2 changes</button>");
  expect(html).toContain("Your yes also covers something that the text does not show.");
  expect(html).not.toContain("Yes, take it");
});

test("the line says which version agents work by", () => {
  const own = (agents_get: number) => page({ approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: false, own: true, agents_get } });
  expect(drawn({ page: own(3) })).toContain("Agents that open the page already read the new version.");
  expect(drawn({ page: own(2) })).toContain("Agents still work by version 2, which you approved.");
});

const policy: Policy = { key: "policies/travel", version: 2, title: "Travel", only_for: [], stands: "now", approved_by: "people/ana", approved_at: "2026-12-01T10:00:00Z", newer_waits: true };
const plain = (html: string) => html.replaceAll(/<\/(?:header|p|div|dt|dd)>/g, " ").replaceAll(/<[^>]+>/g, "").replaceAll(/ +/g, " ").trim();
const HOLDS = "Until a person says yes, the version that Ana approved holds.";

test("a policy says that the approved version still holds", () => {
  const yes = { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: true, own: false, agents_get: 2 };
  const of = (more: object, review: object = {}, me = "people/ben") => plain(drawn({ page: page({ key: "policies/travel", ...more }), policy, me, review: { ...NOTHING, version: 3, since: 2, standing: "waiting", blocks: [], ...review } as unknown as Reviewed }));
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
  expect(plain(drawn({ page: moved, policy, review: { ...NOTHING, version: 2, blocks: [] } as unknown as Reviewed }))).not.toContain("holds");
  expect(plain(drawn()), "no policy").not.toContain("holds");
});

const never = (more: object = {}) => page({ version: 1, newest: 1, approved: undefined, by: { agent: "agents/writer" }, ...more });
const first = { ...NOTHING, version: 1, since: null, standing: "waiting", blocks: [] } as unknown as Reviewed;

// Scenario: page-editing: A page waits for its first yes
test("a page that waits has its yes and its no in its box", () => {
  const html = drawn({ page: never(), review: first });
  expect(plain(html)).toContain("writer wrote it, and it waits for your yes.");
  expect(button(html, "Yes, take it")).not.toContain("disabled");
  expect(button(html, "No")).toBeDefined();
  expect(html, "nothing was approved before it").not.toContain("See the text");
  expect(button(drawn({ page: never(), review: { ...first, since: 2 } }), "See the text")).toBeDefined();
  expect(button(drawn({ page: never(), review: first, isReady: false }), "Yes, take it")).toContain("disabled");
  const reads = drawn({ page: never(), review: first, decides: false });
  expect(plain(reads)).toMatch(/^writer wrote it, and it waits for the yes of a person\.$/);
});

test("what a yes covers and the text does not show stands open beside the yes", () => {
  const html = drawn({ page: never(), review: first, covers: [{ says: "Links that lead to", names: [{ name: "https://bad.example" }] }] });
  expect(html).toContain('aria-label="Your yes also covers"');
  expect(html).toContain("https://bad.example");
  expect(html.indexOf("https://bad.example")).toBeLessThan(html.indexOf("Yes, take it"));
});

test("what others wrote while the page was open has to be read before the yes", () => {
  const html = drawn({ page: never(), review: first, hasRead: false, isReady: false });
  expect(html).toContain("Someone else changed this page while you had it open.");
  expect(button(html, "Yes, take it")).toContain("disabled");
  expect(html, "there is nothing to read yet").not.toContain("I read it");
});

// Scenario: page-editing: Nothing waits
test("where nobody asks for a yes, nothing stands above the text, until this person wants to say one", () => {
  const nothing = never({ waits: false });
  expect(drawn({ page: nothing, review: first })).toBe("");
  expect(drawn({ page: page({ version: 2, newest: 2, waits: false, approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", fields: [], agents_get: 2 } }) })).toBe("");
  const html = drawn({ page: nothing, review: first, isWanted: true });
  expect(html).toContain("Yes means that people and agents can rely on this text");
  expect(button(html, "Yes, take it")).toBeDefined();
});

test("something that is wrong below a page is said also where nobody asks for a yes", () => {
  const weak = { ...first, weak: ["prices/milk"] } as unknown as Reviewed;
  expect(plain(drawn({ page: never({ waits: false }), review: weak }))).toContain("It rests on something that is wrong or in dispute");
});

test("the box shows what counts now beside what is new, and calls a property as the page does", () => {
  const approved = { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [{ name: "stock_g", was: "40", now: "12" }], look: true, own: false, agents_get: 2 };
  const own = plain(drawn({ page: page({ approved }) }));
  expect(own).toMatch(/^Ben changed Stock g of Zhu.* Now 40 New 12 /);
  expect(own).not.toContain("stock_g");
  const values = [{ key: "teas/zhu", title: "Zhu", name: "price_per_kg", was: "4", now: "5" }];
  expect(plain(drawn({ page: page({ approved: { ...approved, fields: [] }, values }) }))).toMatch(/^Ben changed Price per kg of Zhu.* Now 4 New 5 /);
  // What was not approved in this page moved below it.
  const below = plain(drawn({ page: page({ version: 2, newest: 2, approved: { ...approved, fields: [] }, values }) }));
  expect(below).toContain("Out of date. It says 4 for Price per kg of Zhu. The newest is 5.");
  expect(below).toContain("Still right");
});

test("what came while the page was open stands on a line of its own, between what changed and the answers", () => {
  const order = (html: string, parts: string[]) => {
    const at = parts.map((part) => html.indexOf(part));
    expect(at).not.toContain(-1);
    expect([...at].sort((a, b) => a - b)).toEqual(at);
  };
  const late = '<div class="late"><p>';
  order(drawn({ isSeen: false }), ["Ben</bdi></b> changed ", late, ">I read it<", "</div>", ">Yes, take it<", ">No<", ">See the text<"]);
  order(drawn({ page: page({ approved: { ...page().approved!, look: false } }), hasRead: false, news: review }), ["Ben</bdi></b> changed it", late, ">I read it<", "</div>", ">Yes, take it<", ">No<", ">See the text<"]);
  // Without it the line is as in the design.
  expect(drawn()).not.toContain(late);
});

test("whoever says no writes why in the same box, and nothing else can be pressed by mistake", () => {
  for (const one of [{}, { page: never(), review: first }]) {
    const html = drawn({ ...one, note: <input aria-label="What is wrong?" /> });
    expect(html).toContain('aria-label="What is wrong?"');
    expect(html).not.toContain(">Yes, take it<");
  }
  // Also where nobody asked for a yes, such as when somebody takes back theirs.
  expect(drawn({ page: never({ waits: false }), review: first, note: <input aria-label="Why" /> })).toContain('aria-label="Why"');
});

test("a value that has no property says too what it was and what it is", () => {
  const values = [{ key: "prices/milk", title: "Milk", name: null, was: "1.20", now: "1.50" }];
  const approved = { version: 3, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [], look: true, own: false, agents_get: 3 };
  expect(plain(drawn({ page: page({ approved, values }) }))).toContain("Out of date. It says 1.20 for Milk. The newest is 1.50.");
  expect(plain(drawn({ page: page({ approved: { ...approved, version: 2 }, values }) }))).toMatch(/^Ben changed Milk.* Now 1.20 New 1.50 /);
});

test("the answers are there as long as nobody writes a note", () => {
  const behind = page({ version: 2, newest: 2, approved: { version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [], look: true, own: false, agents_get: 2 }, moved: [{ key: "teas/oolong", version: 2 }] });
  expect(button(drawn({ note: false }), "Yes, take it")).toBeDefined();
  expect(button(drawn({ note: false, page: never(), review: first }), "Yes, take it")).toBeDefined();
  expect(drawn({ note: false, page: behind })).toContain(">Still right</button>");
});

test("an agent that wrote what waits is a link to it, and a person is a name", () => {
  expect(drawn({ page: page({ by: { agent: "agents/writer" } }) })).toContain('<a href="/agents/writer"><bdi>writer</bdi></a>');
  expect(drawn()).not.toContain('href="/people');
});

// Scenario: web-pages: What a page rests on has its title
test("what moved under a page is called by its title", () => {
  const yes = { version: 3, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [], look: true, own: false, agents_get: 3 };
  const moved = page({ approved: yes, moved: [{ key: "varieties/black-krim", version: 4 }] });
  expect(plain(drawn({ page: moved, called: { "varieties/black-krim": "Black Krim" } }))).toContain("Out of date. Black Krim, which it rests on, has changed.");
  // Nobody says what it is called if this person may not read it, or if the answer is not here yet.
  expect(plain(drawn({ page: moved }))).toContain("Black krim, which it rests on, has changed.");
});

// Scenario: decide-today: A corrected page that is out of date gets its yes
test("a page that is out of date gets its yes beside what changed below it", () => {
  const below = [{ key: "prices/milk", used: 1, version: 2, was: 1.2, now: 1.5, by: { person: "people/ben" }, at: null }];
  const moved = [{ key: "prices/milk", version: 2 }];
  const old = { ...review, moved: ["prices/milk"] } as unknown as Reviewed;
  const yes = { version: 3, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [], look: true, own: false, agents_get: 3 };
  // As it was approved, corrected since, and never approved.
  for (const [one, name] of [[page({ approved: yes, moved, below }), "Still right"], [page({ moved, below }), "Yes, take it"], [never({ moved, below }), "Yes, take it"]] as const) {
    const html = drawn({ page: one, review: { ...old, version: one.version } });
    expect(plain(html)).toMatch(/Milk was: 1\.2 now: 1\.5/);
    expect(button(html, name), name).not.toContain("disabled");
    // Scenario: decide-today: What moved is not on the screen yet
    expect(button(drawn({ page: one, review: old, hasBelow: false }), name), name).toContain("disabled");
    expect(button(drawn({ page: one, review: old, isSeen: false }), name), name).toContain("disabled");
  }
  expect(plain(drawn({ page: never({ moved, below }), review: old }))).toContain("Your yes also says that this page is still right with what changed below it.");
  // What moved further down has to be mended there first.
  expect(plain(drawn({ page: never(), review: old, isReady: false }))).toContain("It can be approved when what it rests on is up to date.");
});

// Scenario: decide-today: Something below is closed to the person
test("what a person may not read is told, and no yes covers it", () => {
  const below = [{ key: "prices/milk", used: 1, version: 2, was: 1.2, now: 1.5, by: { person: "people/ben" }, at: null }];
  const yes = { version: 3, by: "people/ana", at: "2026-12-01T10:00:00Z", words: false, fields: [], look: true, own: false, agents_get: 3 };
  for (const more of [{ moved: [], below: [] }, { moved: [{ key: "prices/milk", version: 2 }], below }]) {
    const closed = { ...more, closed: 1 };
    for (const [one, name] of [[page({ approved: yes, ...closed }), "Still right"], [page(closed), "Yes, take it"], [never(closed), "Yes, take it"]] as const) {
      const old = { ...review, version: one.version, moved: ["prices/milk"] } as unknown as Reviewed;
      const html = drawn({ page: one, review: old, isReady: mayApprove(one, old, one.version, true) });
      expect(plain(html), name).toContain("that you may not read changed");
      expect(button(html, name) ?? "disabled", name).toContain("disabled");
    }
  }
});
