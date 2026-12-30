import { expect, test } from "vitest";

import { Answers } from "./answers.ts";
import { chance } from "./chance.ts";
import type { Answer } from "./shapes.ts";

type OnItsWay = { question: string; at: number; give: (answer: Answer<unknown>) => void; fail: (why: unknown) => void };

/** A server whose answers wait until the test lets one through, and a clock that the test moves. */
function stage() {
  const line: OnItsWay[] = [];
  const timers: (() => void)[] = [];
  const server = { now: 1, asked: 0 };
  const answers = new Answers(
    (question) =>
      new Promise((give, fail) => {
        server.asked++;
        // It is worked out now and arrives later.
        line.push({ question, at: server.now, give, fail });
      }),
    (_wait, run) => void timers.push(run),
  );
  const settle = async () => {
    for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  };
  return { answers, line, server, settle, timers };
}

/// Scenario: web-client: A person sees their own save
test("a list from before a save is never shown as the newest, in 10,000 orders", async () => {
  for (let seed = 1; seed <= 10_000; seed++) {
    const below = chance(seed * 104_729);
    const { answers, line, server, settle, timers } = stage();
    let known = 0;
    let shown = 0;
    const look = () => {
      const now = answers.read("list");
      const at = now.answer?.at ?? 0;
      expect(at, `${seed}: went back`).toBeGreaterThanOrEqual(shown);
      if (now.state === "fresh") expect(at, `${seed}: old and called fresh`).toBeGreaterThanOrEqual(known);
      shown = at;
    };
    answers.watch("list", look);
    const step = async (what: number) => {
      if (what === 0) server.now++;
      // News or an own save. It may come late, or twice.
      if (what === 1) {
        const news = 1 + below(server.now);
        known = Math.max(known, news);
        answers.changed(news);
      }
      if (what === 2) timers.shift()?.();
      if (what > 2) {
        const one = line.splice(below(line.length || 1), 1)[0];
        if (what === 3) one?.fail("no line");
        else if (one) {
          // The server may answer from an index that has not come so far.
          const at = Math.max(1, one.at - (what === 4 ? below(3) : 0));
          one.give({ at, value: at });
        }
      }
      await settle();
      expect(line.length, `${seed}: asked twice at once`).toBeLessThanOrEqual(1);
      look();
    };
    for (let turn = 0; turn < 12; turn++) await step(below(5));
    answers.changed((known = server.now));
    for (let turn = 0; turn < 20 && answers.read("list").state !== "fresh"; turn++) await step(line.length > 0 ? 5 : 2);
    expect(answers.read("list"), `${seed}`).toEqual({ state: "fresh", answer: { at: server.now, value: server.now } });
  }
});

test("what nobody looks at is not asked again", async () => {
  const { answers, line, server, settle } = stage();
  const end = answers.watch("list", () => {});
  line.shift()!.give({ at: 1, value: "one" });
  await settle();
  end();
  answers.changed(2);
  expect(server.asked).toBe(1);
  expect(answers.read("list")).toEqual({ state: "asking" });
});

test("an answer that comes after forgetting is thrown away", async () => {
  const { answers, line, settle, timers } = stage();
  answers.watch("list", () => {});
  answers.forget();
  line.shift()!.give({ at: 9, value: "a name" });
  await settle();
  expect(answers.read("list")).toEqual({ state: "asking" });
  expect(timers).toHaveLength(0);
});

test("after forgetting nothing is asked again by itself", async () => {
  const { answers, line, server, settle, timers } = stage();
  answers.watch("list", () => {});
  line.shift()!.fail("no line");
  await settle();
  answers.forget();
  timers.shift()!();
  expect(server.asked).toBe(1);
});

test("a failure is said, keeps the last answer and is tried again", async () => {
  const { answers, line, settle, timers } = stage();
  answers.watch("list", () => {});
  line.shift()!.give({ at: 1, value: "one" });
  await settle();
  answers.changed(2);
  line.shift()!.fail("no line");
  await settle();
  expect(answers.read("list")).toEqual({ state: "failed", why: "no line", answer: { at: 1, value: "one" } });
  timers.shift()!();
  line.shift()!.give({ at: 2, value: "two" });
  await settle();
  expect(answers.read("list")).toEqual({ state: "fresh", answer: { at: 2, value: "two" } });
  answers.changed(3);
  expect(answers.read("list").state).toBe("asking");
});

test("a question is asked again for what is no commit, also while it is on its way", async () => {
  const { answers, line, server, settle } = stage();
  answers.watch("who", () => {});
  answers.watch("list", () => {});
  line.shift()!.give({ at: 1, value: "one" });
  await settle();
  answers.again("who");
  expect(answers.read("who")).toEqual({ state: "asking", answer: { at: 1, value: "one" } });
  answers.again("who");
  // The first of the two may be from before the second change.
  line.splice(1, 1)[0]!.give({ at: 1, value: "two" });
  await settle();
  expect(answers.read("who").state).toBe("asking");
  line.splice(1, 1)[0]!.give({ at: 1, value: "three" });
  await settle();
  expect(answers.read("who")).toEqual({ state: "fresh", answer: { at: 1, value: "three" } });
  // The list was asked once, and nobody asked for a question that is not in sight.
  answers.again("other");
  expect(server.asked).toBe(4);
});

test("after the server was put back, all in sight is asked again and the past is gone", async () => {
  const { answers, line, settle } = stage();
  answers.watch("list", () => {});
  line.shift()!.give({ at: 9, value: "from the future" });
  await settle();
  answers.changed(12);
  answers.afresh(0);
  expect(answers.read("list")).toEqual({ state: "asking" });
  line.shift()!.give({ at: 12, value: "too late" });
  await settle();
  expect(answers.read("list")).toEqual({ state: "asking" });
  line.shift()!.give({ at: 0, value: "now" });
  await settle();
  expect(answers.read("list")).toEqual({ state: "fresh", answer: { at: 0, value: "now" } });
});

/** A part of a page is drawn first and watches a moment later. */
test("an answer that comes between drawing and watching is told", async () => {
  const { answers, line, settle } = stage();
  const end = answers.watch("list", () => undefined);
  const drawnWith = { answer: answers.read("list").answer };
  expect(drawnWith.answer).toBeUndefined();
  line[0]?.give({ at: 1, value: ["Ash"] });
  await settle();
  let told = 0;
  answers.watch("list", () => void told++, drawnWith);
  expect(told).toBe(1);
  answers.watch("list", () => void told++, { answer: answers.read("list").answer });
  answers.watch("other", () => void told++, { answer: undefined });
  expect(told, "who saw it already needs no second telling").toBe(1);
  end();
});

/// Scenario: desktop-app: A page is asked for before the click
test("what is asked ahead is there for whoever watches next, and is not asked twice", async () => {
  const { answers, line, server, settle } = stage();
  answers.ahead("page");
  answers.ahead("page");
  expect(line).toHaveLength(1);
  line.shift()!.give({ at: server.now, value: "text" });
  await settle();
  const end = answers.watch("page", () => undefined);
  expect(answers.read("page")).toMatchObject({ state: "fresh", answer: { value: "text" } });
  expect(server.asked).toBe(1);
  end();
});

test("what was asked ahead and changed meanwhile is asked anew, and never shown as the newest", async () => {
  const { answers, line, server, settle } = stage();
  answers.ahead("page");
  line.shift()!.give({ at: server.now, value: "old" });
  await settle();
  server.now = 2;
  answers.changed(2);
  expect(answers.read("page")).toEqual({ state: "asking" });
  // One that did not come is no failure of a page that nobody opened.
  answers.ahead("page");
  line.shift()!.fail(new Error("no line"));
  await settle();
  expect(answers.read("page")).toEqual({ state: "asking" });
  answers.watch("page", () => undefined);
  expect(line).toHaveLength(1);
});
