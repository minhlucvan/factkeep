import { expect, test } from "vitest";

import { Refusal } from "../../client/wire.ts";
import type { Agents, AtWork } from "../../client/shapes.ts";
import { ADMIN, answerers, askedAt, named, withoutAt, waitsFor, mayPut, workFrom } from "./asked.ts";
import { isMoved } from "../deciding.tsx";

type One = Agents["agents"][number];
const one = (agent: string, own: Partial<One> = {}, window = true): One => ({ agent: `agents/${agent}`, seat: { place: "sees", window, tools: {} }, stands: "team", quiet: false, approved: 1, ...own });
const agents = (...all: One[]): Agents => ({ agents: all });
/** All of these have a handbook, and any other was made by hand. */
const pages = (...all: string[]) => all.map((name) => ({ key: `agents/${name}`, version: 1 })) as AtWork["agents"];

test("whoever is likely to answer soon comes first, and nobody who is out", () => {
  const names = (...all: One[]) => answerers(agents(...all), []).map(({ agent }) => agent.slice(7));
  const away = [one("far", { quiet: true }), one("near", { quiet: true }, false), one("gone", { stands: "out" }), one("here")];
  expect(names(...away, one("admin"))).toEqual(["here", "near", "far", "admin"]);
  expect(names(...away, one("admin", { quiet: true }))).toEqual(["here", "far", "near", "admin"]);
  // Nobody starts an agent whose handbook has no yes.
  expect(names(one("far", { quiet: true }), one("new", { quiet: true, approved: undefined }, false), one("admin"))).toEqual(["far", "new", "admin"]);
  expect(names(one("admin")), "admin answers if nobody else can").toEqual(["admin"]);
});

test("nobody is asked whose handbook waits or got a no, because the question would wait for ever", () => {
  const none = { approved: undefined };
  const all = agents(one("refused", none), one("waits", { ...none, waits: 1 }), one("by-hand", none), one("better", { waits: 2 }));
  expect(answerers(all, pages("refused", "waits", "better")).map(({ agent }) => agent)).toEqual(["agents/by-hand", "agents/better"]);
});

test("a question says what it waits for", () => {
  const all = agents(one("writer"), one("helper", {}, false), one("admin"));
  const waits = (stage: "ready" | "claimed" | "dropped", to: string, quiet = false, by = all) => waitsFor({ stage, for: `agents/${to}`, quiet }, by);
  expect(waits("claimed", "writer")).toEqual({ is: "read" });
  expect(waits("dropped", "writer", true)).toEqual({ is: "dropped" });
  expect(waits("ready", "writer")).toEqual({ is: "soon" });
  expect(waits("ready", "writer", true)).toEqual({ is: "start", start: "agents/writer" });
  expect(waits("ready", "helper", true)).toEqual({ is: "by admin" });
  expect(waits("ready", "helper", false, agents(one("helper", {}, false)))).toEqual({ is: "start", start: ADMIN });
});

test("an @ at the beginning of a word asks who answers, and goes when somebody is chosen", () => {
  const typed = (was: string, now: string, caret = now.length) => askedAt(was, now, caret);
  expect([typed("", "@"), typed("Is it ", "Is it @"), typed("Is it dear?", "@Is it dear?", 1)]).toEqual([0, 6, 0]);
  // An address is no question about somebody, and neither is an @ that stands there already.
  expect([typed("me", "me@"), typed("@w", "@"), typed("@ ", "@ d")]).toEqual([undefined, undefined, undefined]);
  expect([withoutAt("Is it @ dear?", 6), withoutAt("@wri", 0), withoutAt("Is it @", 6), withoutAt("Is it dear?", 6)]).toEqual(["Is it dear?", "", "Is it ", "Is it dear?"]);
});

test("admin that said nothing for three minutes may be closed, and the question says so", () => {
  const now = Date.parse("2026-02-06T09:30:00Z");
  const waits = (heard_at: string) => waitsFor({ stage: "ready", for: "agents/helper", quiet: true }, agents(one("helper", {}, false), one("admin", { heard_at })), now);
  // A command that waits asks at least every 100 seconds, and the server writes that down once a minute.
  expect(waits("2026-02-06T09:27:20Z")).toEqual({ is: "by admin" });
  expect(waits("2026-02-06T09:28:15Z")).toEqual({ is: "by admin" });
  expect(waits("2026-02-06T09:18:00Z")).toEqual({ is: "start", start: ADMIN, heard: "2026-02-06T09:18:00Z" });
});

test("the name behind @ says who answers", () => {
  const all = [one("writer"), one("buyer")];
  expect(named("Is it @Buyer still dear?", all)).toEqual({ to: "agents/buyer", question: "Is it still dear?" });
  expect(named("@writer Why?", all)).toEqual({ to: "agents/writer", question: "Why?" });
  expect(named("Ask me@buyer or @nobody", all)).toEqual({ question: "Ask me@buyer or @nobody" });
  expect(named("first @nobody then @buyer", all).to).toBe("agents/buyer");
});

test("work that comes of an answer needs the yes of a person", () => {
  expect(workFrom({ question: "sys/questions/a", version: 2 }, "agents/writer", " Say it on the page \n and in the shop ")).toEqual({
    question: "sys/questions/a", saw: 2, for: "agents/writer", title: "Say it on the page", goal: "Say it on the page \n and in the shop", needs_yes: true,
  });
  expect(workFrom({ question: "sys/questions/a", version: 2 }, "agents/writer", " \n ")).toBeUndefined();
});

test("nobody puts an answer into a page that is locked, or puts it there twice", () => {
  const answer = {};
  expect([mayPut({}, { answer, kept: null }), mayPut({ locked: true }, { answer, kept: null }), mayPut({}, { answer, kept: 3 }), mayPut({}, { answer: null, kept: null })]).toEqual([true, false, false, false]);
});

test("only the server says that something changed meanwhile, and no lost answer does", () => {
  const no = (status: number) => new Refusal(status, { code: "x", message: "x" });
  expect([no(409), no(400), no(503), new TypeError("no answer")].map(isMoved)).toEqual([true, false, false, false]);
});
