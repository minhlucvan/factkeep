import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { BriefShown } from "../client/shapes.ts";
import { changesIn, isStill, NONE, pagesOf, placeOfBrief, rowsOf, type Changes } from "./brief.ts";
import { Suggested, Thinking } from "./brief-window.tsx";

const page = (key: string, title: string, about = "") => ({ key, title, about });
const brief = (more: Partial<BriefShown> = {}): BriefShown => ({ brief: "sys/tasks/51d0", version: 2, is: "suggested", text: "An open day in June: who comes, what it costs", place: "open-day", for: "agents/reporter", quiet: false, pages: [page("open-day", "Open day", "The short version"), page("open-day/guests", "Guests"), page("open-day/costs", "Costs")], ...more });
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");
const show = (one: BriefShown, changes: Changes = NONE) => renderToStaticMarkup(<Suggested brief={one} changes={changes} onChange={() => undefined} onWrite={() => undefined} onAgain={() => undefined} onDrop={() => undefined} why="" />);

test("the pages lie in the place that was chosen, and else at a free one with the first words", () => {
  expect(placeOfBrief("An open day in June: who comes", "shop", [])).toBe("shop");
  expect(placeOfBrief("An open day in June: who comes, and when", "", [])).toBe("an-open-day-in-june");
  expect(placeOfBrief("Compare our suppliers. Soon.", "", ["compare-our-suppliers"])).toBe("compare-our-suppliers-2");
  // No words of which an address can be made.
  expect(placeOfBrief("？", "", [])).toBe("page");
});

// Scenario: web-pages: An agent suggests pages
test("the window shows what the agent would write, and that nothing counts yet", () => {
  const html = show(brief());
  expect(plain(html)).toContain("An open day in June: who comes, what it costs");
  expect([...html.matchAll(/<input[^>]*value="([^"]*)"/g)].map(([, title]) => title)).toEqual(["Open day", "Guests", "Costs", ""]);
  expect(html).toContain('placeholder="Another page"');
  expect(plain(html)).toContain("They come as drafts. Nothing counts before you say yes.");
  expect(plain(html)).toContain("|Write these 3|Change what I said|");
  expect(plain(show(brief({ pages: [page("open-day", "Open day")] })))).toContain("|Write this page|");
});

// Scenario: web-pages: The list is changed
test("only the pages that the person wants are written, with their titles", () => {
  const changes: Changes = { off: ["open-day/costs"], titles: { "open-day/guests": " Who comes ", "open-day": "  " }, added: ["What it costs", "Guests"] };
  expect(pagesOf(brief(), changes)).toEqual([
    page("open-day", "Open day", "The short version"),
    page("open-day/guests", "Who comes"),
    page("open-day/what-it-costs", "What it costs"),
    // No two pages have one place.
    page("open-day/guests-2", "Guests"),
  ]);
  expect(plain(show(brief(), changes))).toContain("|Write these 4|");
});

test("the page above the others stays, and the others stand below it", () => {
  expect(rowsOf(brief(), NONE).map(({ key, isTop, isOn }) => [key, isTop, isOn])).toEqual([["open-day", true, true], ["open-day/guests", false, true], ["open-day/costs", false, true]]);
  // Without one above them, each can go. The last one stays.
  const flat = brief({ place: "shop", pages: [page("shop/a", "A"), page("shop/b", "B")] });
  expect(rowsOf(flat, NONE).map(({ isTop }) => isTop)).toEqual([false, false]);
  expect(rowsOf(flat, { ...NONE, off: ["shop/a"] }).map(({ mayGo }) => mayGo)).toEqual([true, false]);
});

// Scenario: web-pages: The window is closed meanwhile
test("what someone changed in the list is kept as words, and anything else there is no change", () => {
  const changes: Changes = { off: ["a"], titles: { b: "B" }, added: ["C"] };
  expect(changesIn(JSON.stringify(changes))).toEqual(changes);
  expect(changesIn("")).toEqual(NONE);
  expect(changesIn("no list")).toEqual(NONE);
  expect(["asked", "thinks", "suggested"].every((is) => isStill(brief({ is } as Partial<BriefShown>)))).toBe(true);
  expect(isStill(brief({ is: "written" }))).toBe(false);
});

// Scenario: web-pages: The computer of the agent is off
test("an agent that is off begins later, and the window says so", () => {
  const says = (more: Partial<BriefShown>) => plain(renderToStaticMarkup(<Thinking brief={brief({ is: "asked", pages: [], ...more })} onAgain={() => undefined} onDrop={() => undefined} why="" />));
  expect(says({ quiet: true })).toContain("The computer of reporter is off, so it begins later.");
  expect(says({})).toContain("reporter thinks about which pages you need.");
  expect(says({})).not.toContain("is off");
  expect(plain(show(brief({ quiet: true })))).toContain("The computer of reporter is off, so it begins later.");
  // An agent gave it back, with a reason.
  expect(says({ is: "dropped", note: "I may not read that place." })).toContain("I may not read that place.");
});
