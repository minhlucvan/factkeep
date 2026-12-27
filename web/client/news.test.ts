import { expect, test } from "vitest";

import { chance } from "./chance.ts";
import { News, SILENCE, type Tab } from "./news.ts";
import type { Change } from "./shapes.ts";
import { Refusal } from "./wire.ts";

type Question = { at: number; until: number; give: () => void };

/** A server, a browser with many tabs, and a clock that the test moves. */
function world({ hasLocks }: { hasLocks: boolean }) {
  let now = 0;
  let timers: { at: number; run: () => void }[] = [];
  const later = (wait: number, run: () => void) => void timers.push({ at: now + wait, run });
  const settle = async () => {
    for (let turn = 0; turn < 60; turn++) await Promise.resolve();
  };

  const server = {
    /** The page that each commit changed. */
    commits: [] as string[],
    waits: new Set<Question>(),
    most: 0,
    isDown: false,
    /** Something between passes nothing on. */
    isHeldBack: false,
    refuses: undefined as Refusal | undefined,
    write(key: string) {
      server.commits.push(key);
      for (const one of [...server.waits]) one.give();
    },
  };
  const changesAfter = (since: number, limit: number) => {
    const part = server.commits.slice(since, since + limit);
    const changed = part.map((key, at) => ({ key, version: since + at + 1, commit: since + at + 1 }) as Change);
    return { changed, upto: since + part.length, more: since + part.length < server.commits.length };
  };
  const ask = <Value>(signal: AbortSignal | undefined, wait: number, isNow: () => boolean, answer: () => Value) =>
    new Promise<Value>((give, fail) => {
      if (server.isDown) return fail(new Error("no line"));
      const one: Question = { at: now, until: now + wait * 1000, give: () => finish() };
      const over = () => {
        server.waits.delete(one);
        signal?.removeEventListener("abort", stop);
      };
      const stop = () => {
        over();
        fail(new Error("stopped"));
      };
      const finish = () => {
        if (server.isHeldBack) return;
        over();
        if (server.refuses) fail(server.refuses);
        else give(answer());
      };
      signal?.addEventListener("abort", stop);
      server.waits.add(one);
      server.most = Math.max(server.most, server.waits.size);
      if (server.refuses || isNow() || wait === 0) finish();
      else later(wait * 1000, () => void (server.waits.has(one) && finish()));
    });

  const channels = new Map<string, Set<{ onmessage: BroadcastChannel["onmessage"] }>>();
  const browser = { losesWords: false };
  const queue: { isTaken: boolean; line: (() => void)[] } = { isTaken: false, line: [] };
  const next = () => {
    const first = queue.line.shift();
    queue.isTaken = !!first;
    first?.();
  };

  function open(isSeen = true) {
    const seen = { is: isSeen, tell: new Set<() => void>() };
    const heard: string[] = [];
    const states: string[] = [];
    const known = { from: undefined as number | undefined, upto: 0 };
    const tab: Tab = {
      isSeen: () => seen.is,
      watchSeen: (tell) => {
        seen.tell.add(tell);
        return () => void seen.tell.delete(tell);
      },
      channel: (name) => {
        const those = channels.get(name) ?? new Set();
        channels.set(name, those);
        const own = {
          onmessage: null as BroadcastChannel["onmessage"],
          postMessage: (data: unknown) => {
            if (browser.losesWords) return;
            const copy = structuredClone(data);
            for (const other of [...those]) {
              if (other !== own) queueMicrotask(() => other.onmessage?.call(null as never, { data: copy } as MessageEvent));
            }
          },
          close: () => void those.delete(own),
        };
        those.add(own);
        return own;
      },
    };
    if (hasLocks) {
      tab.alone = async (_name, signal, hold) => {
        if (queue.isTaken) await new Promise<void>((mine) => queue.line.push(mine));
        queue.isTaken = true;
        if (!signal.aborted) await hold();
        next();
      };
    }
    const news = new News(
      "tea",
      {
        head: (signal) => ask(signal, 0, () => true, () => server.commits.length),
        changed: (since, wait, signal) => {
          if (since > server.commits.length) return Promise.reject(new Refusal(404, { code: "unknown_commit", message: "" }));
          return ask(signal, wait, () => server.commits.length > since, () => changesAfter(since, 200));
        },
      },
      {
        changed: (changed, upto) => {
          expect(upto).toBeGreaterThan(known.upto);
          known.upto = upto;
          heard.push(...changed.map((one) => one.key));
        },
        afresh: (upto) => {
          known.from ??= upto;
          known.upto = upto;
          states.push("afresh");
        },
        away: (isAway) => void states.push(isAway ? "away" : "answers"),
        ended: () => void states.push("ended"),
      },
      tab,
      later,
    );
    const see = (is: boolean) => {
      seen.is = is;
      for (const tell of [...seen.tell]) tell();
    };
    return { heard, known, news, see, states };
  }

  /** Moves the clock, one timer after the other. */
  async function pass(time: number) {
    const until = now + time;
    await settle();
    for (;;) {
      timers.sort((one, two) => one.at - two.at);
      const first = timers[0];
      if (!first || first.at > until) break;
      timers = timers.slice(1);
      now = first.at;
      first.run();
      await settle();
    }
    now = until;
  }
  return { browser, open, pass, server, settle };
}

/// Scenario: web-client: Eight tabs are open
test.each([true, false])("eight tabs hear a change over one line, with locks: %s", async (hasLocks) => {
  const { open, pass, server } = world({ hasLocks });
  const tabs = Array.from({ length: 8 }, (_, at) => open(at === 0));
  await pass(40_000);
  server.most = server.waits.size;
  expect(server.waits.size).toBe(1);
  server.write("teas/zhu");
  await pass(2_000);
  expect(tabs[0]?.heard).toEqual(["teas/zhu"]);
  // A browser opens at most six connections, so the others must not hold one.
  expect(server.most).toBe(1);

  // Another tab comes into sight, and learns what it missed.
  tabs[0]?.see(false);
  tabs[5]?.see(true);
  await pass(2_000);
  server.write("teas/assam");
  await pass(2_000);
  expect(tabs[5]?.heard.at(-1)).toBe("teas/assam");
  expect(server.waits.size).toBe(1);
});

test.each([true, false])("a tab that was hidden asks for all that it missed, with locks: %s", async (hasLocks) => {
  const { browser, open, pass, server } = world({ hasLocks });
  // With locks, another tab has the line, and its words get lost.
  if (hasLocks) open(false);
  const tab = open();
  await pass(1_000);
  tab.see(false);
  await pass(1_000);
  expect(server.waits.size).toBe(hasLocks ? 1 : 0);
  browser.losesWords = true;
  // The server tells 200 at once.
  for (let at = 0; at < 450; at++) server.write(`page ${at}`);
  await pass(60_000);
  expect(tab.heard).toEqual([]);
  tab.see(true);
  await pass(1_000);
  expect(tab.heard).toHaveLength(450);
});

test("when the tab that asks closes, another one goes on and nothing is lost", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const [first, second] = [open(), open()];
  await pass(1_000);
  server.write("one");
  first.news.end();
  server.write("two");
  await pass(5_000);
  expect(second.heard).toEqual(["one", "two"]);
  expect(first.heard.length).toBeLessThan(2);
  expect(server.waits.size).toBe(1);
});

/// Scenario: web-client: A network holds the line back
test("a line that passes nothing on is noticed within 20 seconds", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tab = open();
  await pass(1_000);
  server.isHeldBack = true;
  server.write("teas/zhu");
  await pass(SILENCE);
  expect(tab.states.at(-1)).toBe("away");
  server.isHeldBack = false;
  await pass(8_000);
  expect(tab.states.at(-1)).toBe("answers");
  expect(tab.heard).toEqual(["teas/zhu"]);
});

test("words between tabs that get lost are asked for", async () => {
  const { browser, open, pass, server } = world({ hasLocks: true });
  const [, second] = [open(), open()];
  await pass(1_000);
  browser.losesWords = true;
  server.write("one");
  await pass(3_000);
  expect(second.heard).toEqual([]);
  browser.losesWords = false;
  server.write("two");
  await pass(3_000);
  expect(second.heard).toEqual(["one", "two"]);
  // With no word at all it asks by itself.
  browser.losesWords = true;
  server.write("three");
  await pass(2 * SILENCE);
  expect(second.heard).toEqual(["one", "two", "three"]);
});

test("a server that was put back makes every tab begin again", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tabs = [open(), open()];
  for (const key of ["one", "two", "three"]) server.write(key);
  await pass(1_000);
  server.commits.length = 1;
  await pass(20_000);
  for (const tab of tabs) {
    expect(tab.states.filter((state) => state === "afresh")).toHaveLength(2);
    expect(tab.known.upto).toBe(1);
  }
  server.write("again");
  await pass(3_000);
  for (const tab of tabs) expect(tab.heard.at(-1)).toBe("again");
});

test("without a login nothing is asked any more", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tab = open();
  await pass(1_000);
  server.refuses = new Refusal(401, { code: "no_key", message: "" });
  await pass(60_000);
  expect(tab.states.filter((state) => state === "ended")).toHaveLength(1);
  expect(server.waits.size).toBe(0);
});

/// Scenario: web-client: Eight tabs are open
test("every tab in sight ends with every change once, in 500 orders", async () => {
  for (let seed = 1; seed <= 500; seed++) {
    const below = chance(seed * 7_919);
    const { browser, open, pass, server } = world({ hasLocks: seed % 2 === 0 });
    const tabs: ReturnType<typeof open>[] = [];
    let many = 0;
    for (let step = 0; step < 40; step++) {
      const what = below(9);
      if (what < 3) server.write(`page ${many++}`);
      if (what === 3 && tabs.length < 6) tabs.push(open(below(2) === 0));
      if (what === 4) tabs[below(tabs.length || 1)]?.see(below(2) === 0);
      if (what === 5 && tabs.length > 1) tabs.splice(below(tabs.length), 1)[0]?.news.end();
      if (what === 6) server.isDown = below(3) === 0;
      if (what === 7) browser.losesWords = below(3) === 0;
      await pass(below(4_000));
    }
    server.isDown = false;
    browser.losesWords = false;
    for (const tab of tabs) tab.see(true);
    await pass(90_000);
    for (const { heard, known } of tabs) {
      const all = Array.from({ length: many }, (_, at) => `page ${at}`);
      expect(known.upto, `${seed}`).toBe(many);
      expect(heard, `${seed}`).toEqual(all.slice(known.from));
    }
  }
});
