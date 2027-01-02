import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { PluginAsked, PluginLine } from "../../client/shapes.ts";
import { GoingContext, SpaceContext, TellingContext, type Going } from "../using.tsx";
import { whenAsks } from "../when-asks.ts";
import { askedOf } from "./asked.ts";
import { Found } from "./found.tsx";

const asked = (more: Partial<PluginAsked> = {}): PluginAsked => ({ task: "sys/tasks/a/round", tool: "round", title: "round: What is new?", asked_by: "people/ana", asked_at: "2026-02-06T06:00:00Z", stage: "done", refused: false, ...more });
const care = (last: PluginAsked[], more: Partial<PluginLine> = {}): PluginLine =>
  ({ key: "plugins/care", answered: 1, failed: 0, open: 0, seen: null, last, triggers: { morning: { asked: 1, most: 1, last: [], stopped: null } }, versions: [{ version: 1, state: "approved", by: null, at: "2026-02-06T06:00:00Z", bundle: { name: "care", version: "1", tools: { round: { about: "Looks", agent: "agents/admin" }, count: { about: "Counts", run: ["x"] } }, triggers: { morning: { on: "time", at: "06:00", ask: "round", question: "What needs care this morning?" } } } }], ...more }) as PluginLine;

const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
function drawn(line: PluginLine, mayAsk = true): string {
  const [one] = askedOf([line], "agents/admin");
  const answer = { task: "t", tool: "plugins/care/round", stage: "done" as const, answer: { key: "plugins/care/answers/a", version: 1, report: "**Now:** 2 things.\n\n- [ ] The price differs\n- <img src=x>" } };
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }) } as unknown as Going;
  return renderToStaticMarkup(<SpaceContext value={{} as never}><GoingContext value={going}><TellingContext value={{ tell: () => undefined } as never}><Found one={one!} answer={one!.done && answer} mayAsk={mayAsk} /></TellingContext></GoingContext></SpaceContext>);
}

/// Scenario: marketplace: What admin found
test("what it found stands there, with its page and a way to look again", () => {
  const html = drawn(care([asked()]));
  expect(words(html)).toContain("Now: 2 things.");
  expect(words(html)).toContain("The price differs");
  expect(html).toContain("&lt;img src=x&gt;");
  expect(html).toContain('href="/w/plugins/care/answers/a"');
  expect(words(html)).toContain("Look again now");
  expect(words(drawn(care([asked()]), false))).not.toContain("Look again now");
});

/// Scenario: marketplace: A round is on its way
test("while it looks there is no second question, and the last answer stays", () => {
  const html = words(drawn(care([asked(), asked({ task: "sys/tasks/b/round", asked_at: "2026-02-06T09:00:00Z", stage: "claimed" })])));
  expect(html).toContain("It looks now.");
  expect(html).toContain("Now: 2 things.");
  expect(html).not.toContain("Look again now");
  const failed = words(drawn(care([asked(), asked({ asked_at: "2026-02-06T09:00:00Z", stage: "dropped", why: "its computer went away" })])));
  expect(failed).toContain("The last time it did not work. Its computer went away");
});

/// Scenario: marketplace: When admin starts
test("what a plugin asks by itself is known with its time, and only from an approved version", () => {
  const [round] = askedOf([care([])], "agents/admin");
  expect(round?.starts.map(({ how, stopped }) => [whenAsks(how), how.question, stopped])).toEqual([["Every day at 06:00 UTC", "What needs care this morning?", null]]);
  expect(round?.question).toBe("What needs care this morning?");
  expect(askedOf([care([])], "agents/writer")).toEqual([]);
  const waiting = care([]);
  waiting.versions[0]!.state = "waiting";
  expect(askedOf([waiting], "agents/admin")).toEqual([]);
});
