import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Graph, GraphThing, Reviewed, Role } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going } from "../using.tsx";
import { addressTo, whereIn } from "./address.ts";
import { find } from "./choosing.ts";
import { TooMuch } from "./index.tsx";
import { Panel } from "./panel.tsx";
import { build } from "../drawing/index.ts";
import { sumWords, whyOld } from "./words.ts";

const thing = (key: string, title: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title, kind: "page", place: key.split("/")[0]!, standing: "nobody", version: 1, ...more });
const SHOP: Graph = {
  things: [thing("prices/milk", "Milk price", { kind: "value", standing: "waits", value: "2", waits_value: "3", version: 2 }), thing("menu/latte", "Latte", { standing: "approved", out_of_date: true }), thing("menu/new", "New latte"), thing("sources/farm", "The farm", { icon: "truck" })],
  lines: [{ from: 1, to: 0, kind: "rests", behind: true }, { from: 0, to: 3, kind: "rests" }, { from: 2, to: 0, kind: "rests" }],
  total: 4,
  complete: true,
  upto: 1,
};
const review = { version: 2, latest: 2, shown: "mark", unchecked: false, gone: false, moved: [], versions: [{ wrote: [["agent", "agents/buyer"]] }], ruling: { mandate: { key: "mandates/prices", version: 1 }, given_by: "people/ana", accepted: false, stopped: { why: "it moves by 50 percent, and 20 is the limit" } }, recorded_at: "2026-02-06T09:00:00Z" } as unknown as Reviewed;

function drawn(page: React.ReactNode, role: Role = "approve"): string {
  const answers = { read: (question: string) => (question.startsWith("/api/artifact") ? { state: "fresh", answer: { at: 1, value: review } } : { state: "asking" }) };
  const space = { me: { role }, answers } as unknown as Space;
  const going = { place: { before: "", path: "/graph", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }) } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{ say: () => undefined, tell: () => undefined }}>{page}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
}
const wordsOf = (page: string) => page.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");
const panel = (at: number, role?: Role) => {
  const one = build(SHOP, []).things[at]!;
  return drawn(<Panel one={one} isTrace={false} part={{ current: null }} onChoose={() => undefined} onTrace={() => undefined} onClose={() => undefined} />, role);
};

/// Scenario: web-graph: Someone without a mouse or without the picture
test("all lines of a thing stand beside the picture as buttons", () => {
  const milk = wordsOf(panel(0));
  expect(milk).toContain("Rests on 1 The farm");
  expect(milk).toContain("What follows from it 2 Latte");
  expect(milk).toContain("buyer changed it. It moves by 50 percent, and 20 is the limit.");
  expect(panel(0).match(/<button[^>]*class="graph-row"/g)).toHaveLength(4);
});

/// Scenario: web-graph: A page has a sign of its own
test("a page is known by the sign that someone gave it, and one without a sign has the dot", () => {
  expect(panel(0).split("M3 6h11v10H3z")).toHaveLength(2);
  expect(panel(0).match(/class="drawn-dot /g)).toHaveLength(3);
  const { things } = build({ ...SHOP, things: [thing("a/1", "One", { icon: "\u{1F33F}" }), thing("a/2", "Two", { icon: "sun" }), thing("a/3", "Three")], lines: [] }, []);
  expect(things.map(({ mark }) => mark)).toEqual([{ own: "\u{1F33F}" }, { sign: "sun" }, undefined]);
});

test("only who may say yes gets the button, and only a page has the way to its page", () => {
  expect(wordsOf(panel(0))).toContain("Yes, take 3 No Trace it");
  expect(wordsOf(panel(0, "work"))).not.toContain("Yes");
  expect(wordsOf(panel(0, "work"))).toContain("Waits for a yes");
  expect(wordsOf(panel(1))).not.toContain(" No ");
  expect(wordsOf(panel(1))).toContain("Open the page");
  expect(wordsOf(panel(0))).not.toContain("Open the page");
});

/// Scenario: web-graph: What a value that waits has done already
test("what went out of date is said as it is, and not as if the yes did it", () => {
  const milk = wordsOf(panel(0));
  expect(milk).toContain("This rests on the version before Latte");
  expect(milk).not.toContain("If you say yes");
  expect(wordsOf(panel(1))).toContain("Approved Out of date");
});

/// Scenario: web-graph: A space with too many things
test("a part is never drawn as the whole, and one chooses a place", () => {
  const page = drawn(<TooMuch place={null} graph={{ things: [], lines: [], total: 5400, complete: false, upto: 1 }} names={[{ key: "menu", name: "Menu" }]} />);
  expect(wordsOf(page)).toContain("5,400 things are too many for one drawing");
  expect(page).toContain('href="/graph?in=menu"');
  expect(page).not.toContain("<canvas");
});

/// Scenario: web-graph: A place is tied to too much elsewhere
test("a place without its ties elsewhere says so", () => {
  expect(sumWords(40, 12, false)).toBe("40 things, 12 lines. What they are tied to in other places is too much to show");
  expect(sumWords(1, 0, true)).toBe("1 thing, 0 lines");
  expect(sumWords(0, 0, true)).toBe("Nothing here");
});

/// Scenario: web-graph: Looking for one thing
test("a name that begins with the words comes first", () => {
  const { things } = build(SHOP, []);
  expect(find(things, "la").map(({ title }) => title)).toEqual(["Latte", "New latte"]);
  expect(find(things, "m").map(({ title }) => title)).toEqual(["Milk price", "The farm", "Latte", "New latte"]);
  expect(find(things, "  ")).toEqual([]);
});

/// Scenario: web-graph: The address of the graph
test("the address says what is chosen and how it is shown", () => {
  for (const words of ["/graph", "/graph?view=waits&of=prices%2Fmilk", "/graph?in=menu&look=trace&of=menu%2Flatte"]) expect(addressTo(whereIn(new URLSearchParams(words.split("?")[1])))).toBe(words);
  expect(whereIn(new URLSearchParams("look=trace&view=waits")).view).toBe("all");
  expect(whereIn(new URLSearchParams("view=toString")).view).toBe("all");
});

/// Scenario: web-graph: Why a page is out of date
test("why something is out of date names what moved, directly or further below", () => {
  const milk = { cite: 1, key: "prices/milk", title: "Milk price", name: null, was: "2", now: "3", by: null, at: null };
  const rests = (behind: boolean): Graph => ({ ...SHOP, things: SHOP.things.map((one) => ({ ...one, title: one.title })), lines: [{ from: 1, to: 0, kind: "rests", behind: true }, { from: 2, to: 1, kind: "rests", behind }] });
  const [, latte, fresh] = build(rests(false), []).things;
  expect(whyOld(latte!, [milk])).toBe("It rests on 2 for Milk price. The newest is 3.");
  expect(whyOld(latte!)).toBe("It rests on an older version of Milk price.");
  expect(whyOld(fresh!)).toBe("Something below it changed: Milk price.");
  expect(whyOld(build({ ...SHOP, lines: [] }, []).things[1]!)).toBe("Something below it changed.");
});

/// Scenario: web-graph: No to a value
test("a refused value leads to its page, where one can still say yes to it", () => {
  const refused = { ...SHOP, things: [thing("prices/milk", "Milk price", { kind: "value", standing: "refused", value: "2", version: 2 })], lines: [] };
  const one = build(refused, []).things[0]!;
  const html = drawn(<Panel one={one} isTrace={false} part={{ current: null }} onChoose={() => undefined} onTrace={() => undefined} onClose={() => undefined} />);
  const said = wordsOf(html);
  expect(said).toContain("Open the page");
  expect(html).toContain('href="/w/prices/milk"');
  expect(said).not.toContain(" No ");
});

test("a long value has the letters of a text, and a number has large ones", () => {
  const long = build({ ...SHOP, things: [thing("notes/one", "One", { kind: "value", value: "word ".repeat(400) })], lines: [] }, []).things[0]!;
  const of = (one: typeof long) => drawn(<Panel one={one} isTrace={false} part={{ current: null }} onChoose={() => undefined} onTrace={() => undefined} onClose={() => undefined} />);
  expect(of(long)).toContain('class="graph-value is-long"');
  expect(panel(0)).toContain('class="graph-value"');
});
