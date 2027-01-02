import { expect, test } from "vitest";

import type { HarnessAgents, MessageLine } from "../../client/shapes.ts";
import { inboxOf, limitsOf, notYet, outboxOf, standOf, tokensOf, unreadIn, whyStopped } from "./talk.ts";

const NOW = Date.parse("2026-12-29T10:30:00Z");
type Line = HarnessAgents["agents"][number];
const STOCK = "agents/stock";
const TOLD = "2026-12-29T10:29:30Z";
const LONG_AGO = "2026-12-29T09:00:00Z";
const uses = { tokens: 1_200_000, tokens_per_day: 5_000_000, minutes: 240, starts_per_day: 50, memory_mb: 2048, disk_mb: 10_240, hosts: [] };
const line = (more: Partial<Line> = {}): Line => ({ agent: STOCK, heard_at: "2026-12-29T10:29:30Z", work: { runs: false, told_at: TOLD, steps: [], uses, computer: "Office" }, ...more });
const said = (key: string, more: Partial<MessageLine>): MessageLine => ({ key, version: 1, by: "people/ana", at: "2026-12-29T09:00:00Z", says: { words: { text: key } }, state: { waits: {} }, ...more });

/// Scenario: bundle-pages: Three agents
test("one at work, one that waits and one whose computer is off each say so", () => {
  const now = (one: Line) => standOf(one, "people/ana", NOW).is;
  expect(now(line({ work: { runs: true, told_at: TOLD, steps: [], at: "sys/tasks/1" } }))).toBe("work");
  expect(now(line())).toBe("ready");
  expect(now(line({ work: { runs: true, told_at: LONG_AGO, steps: [] } }))).toBe("away");
  expect(now({ agent: STOCK, work: { runs: false, steps: [] } })).toBe("never");
});

/// Scenario: bundle-pages: A check is no runner
test("whoever only tries the walls does not make the agent ready", () => {
  // The login of the agent was just used, but no runner told anything, or none did for long.
  for (const told_at of [undefined, LONG_AGO]) {
    const tried = line({ work: { runs: false, steps: [], ...(told_at && { told_at }) } });
    expect(standOf(tried, "people/ana", NOW)).toEqual({ is: "away", words: "Its computer is off" });
    const halted = { by: "people/ana", at: "2026-12-29T10:00:00Z", arrived: false };
    expect(notYet({ ...tried, halted }, NOW)).toBe("Its computer does not answer, so it may still work");
  }
});

test("a stop says who said it, and that it goes on until the runner did it", () => {
  const halted = { by: "people/ana", at: "2026-12-29T10:00:00Z", arrived: true };
  const words = (one: object) => standOf(line({ halted: { ...halted, ...one } }), "people/ana", NOW).words;
  expect(words({})).toBe("Stopped by you");
  expect(words({ by: "people/tom" })).toBe("Stopped by Tom");
  expect(words({ by: STOCK, why: "it used its tokens" })).toBe("Stopped by itself");
  // Nobody reads "stopped" or "off" before its runner said that all of it is gone.
  expect(words({ arrived: false })).toBe("Has not stopped yet");
  expect(words({ arrived: false, off: true })).toBe("Has not stopped yet");
  expect(words({ arrived: false, by: STOCK })).toBe("Has not stopped yet");
  expect(words({ off: true })).toBe("Turned off");
});

test("an order that nobody confirmed is only told, and a silent computer is no proof", () => {
  const halted = { by: "people/ana", at: "2026-12-29T10:00:00Z", arrived: false };
  expect(notYet(line({ halted }), NOW)).toBe("It is ending all that it started");
  expect(notYet(line({ halted, work: { runs: false, told_at: LONG_AGO, steps: [] } }), NOW)).toBe("Its computer does not answer, so it may still work");
  expect(notYet({ agent: STOCK, halted, work: { runs: false, steps: [] } }, NOW)).toBe("Its computer does not answer, so it may still work");
  expect(notYet(line({ halted: { ...halted, arrived: true } }), NOW)).toBeUndefined();
  const order = (state: MessageLine["state"], says: MessageLine["says"] = { stop: {} }) => inboxOf([said("a", { says, state })], STOCK)[0]?.order;
  expect(order({ waits: {} })).toBe("told it to stop");
  expect(order({ lost: { at: "2026-12-29T09:02:00Z", why: "its computer went off" } })).toBe("told it to stop");
  expect(order({ done: { at: "2026-12-29T09:02:00Z" } })).toBe("stopped it");
  expect(order({ waits: {} }, { off: {} })).toBe("told it to turn off");
  expect(order({ done: { at: "2026-12-29T09:02:00Z" } }, { off: {} })).toBe("turned it off");
});

/// Scenario: bundle-pages: An agent stopped by itself
test("an agent without tokens stopped by itself, and goes on tomorrow", () => {
  const spent = line({ work: { runs: false, told_at: TOLD, steps: [], uses: { ...uses, tokens: 4_900_000, spent: true } } });
  expect(standOf(spent, "people/ana", NOW).is).toBe("itself");
  expect(whyStopped(spent, NOW)).toBe("It used its tokens of today, and goes on tomorrow.");
  expect(tokensOf(spent.work.uses).isSpent).toBe(true);
  expect(whyStopped(line({ halted: { by: STOCK, at: "2026-12-29T10:00:00Z", why: "five times nothing came of it", arrived: true } }), NOW)).toBe("Five times nothing came of it.");
  expect(whyStopped(line(), NOW)).toBeUndefined();
  expect(whyStopped(line({ halted: { by: "people/ana", at: "2026-12-29T10:00:00Z", arrived: true } }), NOW)).toBeUndefined();
});

/// Scenario: agent-wall: Too many calls failed today
test("an agent whose model failed too often says that, and not that its tokens are used", () => {
  const failing = line({ work: { runs: false, told_at: TOLD, steps: [], uses: { ...uses, failing: true } } });
  expect(standOf(failing, "people/ana", NOW)).toEqual({ is: "itself", words: "Stopped by itself" });
  expect(whyStopped(failing, NOW)).toBe("Its model failed too often today, so it goes on tomorrow. Failed calls are not in the tokens here, and may still cost money.");
  expect(tokensOf(failing.work.uses).isSpent).toBe(false);
});

/// Scenario: bundle-pages: The server began anew
test("nobody reads a number that nobody told", () => {
  expect(tokensOf(uses)).toEqual({ words: "1.2 M of 5 M", part: 24, isSpent: false });
  expect(tokensOf({ ...uses, tokens: 5_100_000 })).toMatchObject({ part: 100, isSpent: true });
  expect(tokensOf({ ...uses, tokens: 900, tokens_per_day: 20_000 }).words).toBe("900 of 20 k");
  expect(tokensOf(undefined)).toEqual({ words: "Not known yet", part: undefined, isSpent: false });
  expect(limitsOf(uses).map(({ value }) => value)).toEqual(["5 million", "4 hours", "50", "2 GB", "10 GB", "Only Factkeep and its model"]);
});

/// Scenario: bundle-pages: Inbox and Outbox
test("what people wrote stands in the inbox, and what the agent wrote in the outbox", () => {
  const all = [
    said("a", { state: { done: { at: "2026-12-29T09:01:00Z", text: "One thing." } } }),
    said("b", { state: { lost: { at: "2026-12-29T09:02:00Z", why: "its computer went off" } } }),
    said("c", { by: STOCK, says: { stop: { why: "it used its tokens" } }, state: { done: { at: "2026-12-29T09:05:00Z" } } }),
    said("d", { says: { stop: {} }, state: { done: { at: "2026-12-29T09:06:00Z" } } }),
    said("e", { says: { words: { text: "e", now: true } } }),
  ];
  expect(inboxOf(all, STOCK).map(({ key, stands }) => [key, stands])).toEqual([["a", "answered"], ["b", "lost"], ["d", "did"], ["e", "waits"]]);
  expect(outboxOf(all, STOCK).map(({ key, text, to }) => [key, text, to?.text])).toEqual([["a", "One thing.", "a"], ["c", "it used its tokens", undefined]]);
  expect(unreadIn(all, STOCK)).toBe(1);
});

/// Scenario: agents-as-pages: Read and not answered
test("a message that was read says when, and is not answered by that", () => {
  const read = said("a", { state: { given: { at: "2026-12-29T14:05:00Z" } } });
  expect(inboxOf([read], STOCK).map(({ stands, since }) => [stands, since])).toEqual([["reads", "2026-12-29T14:05:00Z"]]);
  expect([outboxOf([read], STOCK).length, unreadIn([read], STOCK)]).toEqual([0, 0]);
});
