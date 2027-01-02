import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import type { ShownView } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import type { PartOf } from "../folder/index.tsx";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { ViewOnPage } from "../views/index.tsx";
import { PartOfPage } from "./part.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
const telling = { say: () => undefined, tell: () => undefined } as unknown as Telling;
const PART: PartOf = { show: "view", to: "/old/low", title: "What to look at", kind: null, view: null, whole: false, set: { below: "600" } };
const LINKS = { "/old/low": { to: "views/low", title: "What is low", opens: false } } as unknown as Parameters<typeof PartOfPage>[0]["links"];
const low: ShownView = { view: { key: "views/low", version: 3 }, title: "What is low", at: "2026-12-30T09:00:00Z", show: [{ look: "text", text: "All is well" }] };

/** Draws it, and gives what was asked of the server. */
function drawn(what: React.ReactNode, told: { value?: ShownView; why?: unknown }) {
  const asked: string[] = [];
  const kept = new Map<string, object>();
  const read = (question: string) => {
    if (!kept.has(question)) kept.set(question, { state: "fresh", ...("value" in told && { answer: { value: told.value } }), why: told.why });
    asked.push(question);
    return kept.get(question);
  };
  const space = { answers: { read, watch: () => () => undefined }, me: { role: "work" } } as unknown as Space;
  const html = renderToStaticMarkup(<SpaceContext value={space}><GoingContext value={going}><TellingContext value={telling}>{what}</TellingContext></GoingContext></SpaceContext>);
  return { asked: [...new Set(asked)], html, words: html.replaceAll(/<[^>]+>/g, " ").replaceAll(/ +/g, " ").trim() };
}

/// Scenario: views: Two pages, two limits
test("a view is asked with the page on which it stands and what that page sets, and has the words of the page", () => {
  const { asked, words, html } = drawn(<ViewOnPage view="views/low" on="notes/may" title="What to look at" set={{ below: "600" }} />, { value: low });
  // Whoever may write is also told the file, so that they can keep it only for themselves.
  expect(asked).toEqual(['/v1/ask/view {"view":"views/low","on":"notes/may","set":{"below":"600"}}', '/v1/ask/view {"view":"views/low","on":"notes/may","set":{"below":"600"},"file":true}']);
  expect(words).toBe("What to look at All is well");
  expect(html).toContain('href="/pages/views/low"');
});

test("a view that is gone, or that one may not see, says the same as each other part", () => {
  const gone = "What stood here is gone, or you may not see it.";
  expect(drawn(<ViewOnPage view="views/low" on="notes/may" title="Low" />, { why: new Refusal(404, { code: "not_found", message: "no" }) }).words).toBe(gone);
  expect(drawn(<PartOfPage part={{ ...PART, to: "/none" }} page="notes/may" links={{ "/none": { to: null, many: 0 } }} />, {}).words).toBe(gone);
});

test("a page asks nothing about the place of a view, and first brings what draws one", () => {
  const { asked, words } = drawn(<PartOfPage part={PART} page="notes/may" links={LINKS} />, { value: low });
  expect(asked).toEqual([]);
  expect(words).toBe("Opening…");
});

// No name, no address and no button may differ, or a page tells that a view stands there which one may not see.
test("a view that one may not see leaves the same page as one that is gone, down to the last tag", () => {
  const closed = { why: new Refusal(404, { code: "not_found", message: "no" }) };
  const acts = { up: () => undefined, down: () => undefined, off: () => undefined };
  const gone = drawn(<PartOfPage part={{ ...PART, to: "/none" }} page="notes/may" links={{ "/none": { to: null, many: 0 } }} />, {}).html;
  const writes = { change: () => true, move: () => true, off: () => undefined };
  expect(drawn(<PartOfPage part={{ ...PART, to: "/none" }} page="notes/may" links={{ "/none": { to: null, many: 0 } }} acts={writes} />, {}).html).toBe(gone);
  for (const more of [{}, { set: { below: "600" } }, { acts }, { isAlone: true }])
    expect(drawn(<ViewOnPage view="views/low" on="notes/may" title="What to look at" {...more} />, closed).html).toBe(gone);
});
