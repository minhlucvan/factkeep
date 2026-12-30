import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { BriefShown } from "../client/shapes.ts";
import { changesIn, homeOf, isStill, namedIn, NONE, pagesOf, questionOf, rowsOf, withoutName, type Changes } from "./brief.ts";
import { offered } from "./at-names.tsx";
import { Need, Suggested, Thinking } from "./brief-window.tsx";
import { NewJob } from "./new-job.tsx";
import type { Space } from "../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "./using.tsx";

const page = (key: string, title: string, about = "") => ({ key, title, about });
const brief = (more: Partial<BriefShown> = {}): BriefShown => ({ brief: "sys/tasks/51d0", version: 2, is: "suggested", text: "An open day in June: who comes, what it costs", place: "open-day", for: "agents/reporter", quiet: false, pages: [page("open-day", "Open day", "The short version"), page("open-day/guests", "Guests"), page("open-day/costs", "Costs")], ...more });
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");
const show = (one: BriefShown, changes: Changes = NONE) => renderToStaticMarkup(<Suggested brief={one} changes={changes} onChange={() => undefined} onWrite={() => undefined} onAgain={() => undefined} onDrop={() => undefined} why="" />);

// Scenario: web-pages: Nobody said where the pages go
test("pages that go into no other are asked for without a place, and the server finds one", () => {
  expect(questionOf("An open day", "agents/reporter", "")).toEqual({ text: "An open day", for: "agents/reporter" });
  expect(questionOf("An open day", "agents/reporter", "shop")).toEqual({ text: "An open day", for: "agents/reporter", place: "shop" });
});

// Scenario: web-pages: The words of a brief are changed
test("a brief whose place has no page yet stands on its own", () => {
  const places = [{ key: "shop" }];
  expect(homeOf("open-day", places)).toBe("");
  expect(homeOf("shop", places)).toBe("shop");
  // A place below another one is taken only when it is there.
  expect(homeOf("shop/prices", places)).toBe("shop/prices");
  expect(homeOf("", places)).toBe("");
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

const inSpace = (what: React.ReactNode) => {
  const agents = { agents: [{ agent: "agents/admin", stands: "in", quiet: false }, { agent: "agents/penna", stands: "in", quiet: false }] };
  const space = { me: { name: "people/ana", role: "approve" }, answers: { read: (question: string) => (question.includes("agents") ? { answer: { at: 1, value: agents } } : {}), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={{} as Going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

// Scenario: task-plans: No agent is named
test("the box is words, Send and examples, and asks for no agent", () => {
  const html = inSpace(<NewJob below="" />);
  expect(html).toContain('aria-label="What do you need?"');
  expect(plain(html)).toContain("|Send|");
  expect(html).not.toMatch(/admin|penna/);
  // Files come with the address for their bytes, and until then nobody is offered a button for them.
  expect(html).not.toContain("Add files");
});

// Scenario: task-plans: Ana names one
test("the same box asks for pages, and there too a name is only for whoever wants a certain agent", () => {
  const html = inSpace(<Need below="" onAsked={() => undefined} />);
  expect(html).toContain('aria-label="What do you need?"');
  expect(plain(html)).not.toContain("Begin with @");
  expect(questionOf("An open day", undefined, "")).toEqual({ text: "An open day" });
  expect(questionOf("An open day", "agents/penna", "fair")).toEqual({ text: "An open day", for: "agents/penna", place: "fair" });
  const all = ["agents/admin", "agents/penna"];
  expect(namedIn("@penna, write the newsletter", all)).toBe("agents/penna");
  expect(namedIn("Ask @penna for the newsletter", all), "only at the beginning").toBeUndefined();
  expect(namedIn("@pena write it", all), "another agent would be a surprise").toBeNull();
  expect(withoutName("@penna, write the newsletter")).toBe("write the newsletter");
  expect(withoutName("Ask @penna")).toBe("Ask @penna");
});

test("names are offered where a name begins, and in the box only at its beginning", () => {
  const who = ["people/ines", "agents/penna", "agents/print"];
  expect(offered("Ask @p", who)).toEqual(["agents/penna", "agents/print"]);
  expect(offered("mail a@p", who)).toEqual([]);
  expect(offered("Ask @p", who, true)).toEqual([]);
  expect(offered(" @pe", who, true)).toEqual(["agents/penna"]);
});
