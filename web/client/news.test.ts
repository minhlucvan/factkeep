import { expect, test } from "vitest";

import { chance } from "./chance.ts";
import { News, SILENCE, type Tab } from "./news.ts";
import type { NewsEvent } from "./shapes.ts";
import { Refusal } from "./wire.ts";

type Stands = Record<string, number>;
/** One open line, or one question that waits. */
type Listener = { stands: Stands; look: () => void; close: (why?: Error) => void };

const BEAT = 8_000;
const noKey = () => new Refusal(401, { code: "no_key", message: "" });

/** A server with some spaces, a browser with many tabs, and a clock that the test moves. */
function world({ hasLocks, spaces = ["tea"] }: { hasLocks: boolean; spaces?: string[] }) {
  let now = 0;
  let timers: { at: number; run: () => void }[] = [];
  const later = (wait: number, run: () => void) => void timers.push({ at: now + wait, run });
  const settle = async () => {
    for (let turn = 0; turn < 60; turn++) await Promise.resolve();
  };

  const server = {
    /** Up to which commit each space stands. */
    upto: Object.fromEntries(spaces.map((space) => [space, 0])) as Stands,
    /** Marks of another run fit no more. */
    run: 1,
    lines: new Set<Listener>(),
    waits: new Set<Listener>(),
    asked: 0,
    isDown: false,
    /** Something between passes nothing on, or only answers that end. */
    isHeldBack: false as boolean | "lines",
    isBusy: false,
    isSignedIn: true,
    write(space = "tea") {
      server.upto[space] = (server.upto[space] ?? 0) + 1;
      for (const one of [...server.lines, ...server.waits]) one.look();
    },
    close(why?: Error) {
      for (const one of [...server.lines, ...server.waits]) one.close(why);
    },
    goesDown(is: boolean) {
      server.isDown = is;
      if (is) server.close(new Error("no line"));
    },
    startsAgain() {
      server.run++;
      server.close();
    },
    /** This person may no longer see it. */
    takesOut(space: string) {
      delete server.upto[space];
      for (const one of [...server.lines, ...server.waits]) one.look();
    },
  };
  const markOf = (stands: Stands) => JSON.stringify([server.run, stands]);
  const begin = (mark: string | undefined): { stands: Stands; events: NewsEvent[] } => {
    const stands = { ...server.upto };
    const events: NewsEvent[] = [];
    if (mark === undefined) return { stands, events };
    const [run, known] = JSON.parse(mark) as [number, Stands];
    for (const [space, upto] of Object.entries(server.upto)) {
      const at = known[space];
      if (run !== server.run || at === undefined || at > upto) events.push({ event: "again", space, upto });
      else stands[space] = at;
    }
    if (run === server.run) for (const space of Object.keys(known)) if (!(space in server.upto)) events.push({ event: "ended", space });
    return { stands, events };
  };
  const hello = (stands: Stands): NewsEvent => ({ event: "hello", spaces: Object.entries(stands).map(([space, upto]) => ({ space, upto, role: "approve" })) });
  /** What a listener has not heard, and from now on it has. */
  const newer = (stands: Stands): NewsEvent[] => {
    const events: NewsEvent[] = [];
    for (const [space, at] of Object.entries(stands)) {
      const upto = server.upto[space];
      if (upto === undefined) {
        delete stands[space];
        events.push({ event: "ended", space });
      } else if (upto > at) {
        stands[space] = upto;
        events.push({ event: "changed", space, upto, pages: [], more: true });
      }
    }
    return events;
  };
  /** Adds a listener until it is closed or stopped. */
  const listens = <Value>(those: Set<Listener>, signal: AbortSignal, start: (give: (value: Value) => void) => Omit<Listener, "close">, atEnd: () => Value) =>
    new Promise<Value>((give, fail) => {
      if (server.isDown) return fail(new Error("no line"));
      if (!server.isSignedIn) return fail(noKey());
      if (signal.aborted) return fail(new Error("stopped"));
      const over = () => {
        those.delete(one);
        signal.removeEventListener("abort", stop);
      };
      const stop = () => (over(), fail(new Error("stopped")));
      const one: Listener = {
        ...start((value) => (over(), give(value))),
        close: (why) => (over(), why ? fail(why) : give(atEnd())),
      };
      signal.addEventListener("abort", stop);
      those.add(one);
      one.look();
    });

  const line = {
    open: (from: string | undefined, tell: (event: NewsEvent, mark: string | undefined) => void, signal: AbortSignal) => {
      server.asked++;
      if (server.isBusy) return Promise.reject(new Refusal(429, { code: "busy", message: "" }));
      const { stands, events } = begin(from);
      // Several events of one message can break off in the middle, so each comes with the mark before all of them.
      let mark = from;
      let isNew = true;
      const say = (all: NewsEvent[]) => {
        if (server.isHeldBack) return;
        for (const event of all) tell(event, mark);
        mark = markOf(stands);
      };
      return listens<number | undefined>(
        server.lines,
        signal,
        () => {
          const one = {
            stands,
            look: () => {
              if (server.isHeldBack) return;
              if (isNew) say([hello(stands), ...events]);
              isNew = false;
              const news = newer(stands);
              if (news.length) say(news);
            },
          };
          const beat = () => {
            if (![...server.lines].some((it) => it.stands === stands)) return;
            if (!server.isHeldBack && !isNew) tell({ event: "beat" }, (mark = markOf(stands)));
            later(BEAT, beat);
          };
          later(BEAT, beat);
          return one;
        },
        () => 1_000,
      );
    },
    ask: (from: string | undefined, wait: number, signal: AbortSignal) => {
      server.asked++;
      const { stands, events } = begin(from);
      if (from === undefined) events.push(hello(stands));
      const all = () => ({ events: [...events, ...newer(stands)], mark: markOf(stands) });
      return listens<{ events: NewsEvent[]; mark: string }>(
        server.waits,
        signal,
        (give) => {
          let isOver = wait === 0 || events.length > 0;
          const look = () => {
            if (server.isHeldBack === true) return;
            const isBehind = Object.entries(stands).some(([space, at]) => server.upto[space] !== at);
            if (isOver || isBehind) give(all());
          };
          later(wait * 1_000, () => {
            isOver = true;
            if ([...server.waits].some((it) => it.stands === stands)) look();
          });
          return { stands, look };
        },
        all,
      );
    },
    me: () => {
      if (server.isDown) return Promise.reject(new Error("no line"));
      return server.isSignedIn ? Promise.resolve() : Promise.reject(noKey());
    },
  };

  const channels = new Map<string, Set<{ onmessage: BroadcastChannel["onmessage"] }>>();
  const browser = { losesWords: false };
  const queue: { isTaken: boolean; line: (() => void)[] } = { isTaken: false, line: [] };
  const next = () => {
    const first = queue.line.shift();
    queue.isTaken = !!first;
    first?.();
  };

  function open(isSeen = true, space = "tea") {
    const seen = { is: isSeen, tell: new Set<() => void>() };
    const states: string[] = [];
    /** What this tab was told, one after the other. */
    const heard: number[] = [];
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
            if (!those.has(own)) throw new Error("it is closed");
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
    const mine = {
      ...line,
      me: () => (space in server.upto ? line.me() : Promise.reject(new Refusal(404, { code: "no_space", message: "" }))),
    };
    const news = new News(
      space,
      mine,
      {
        changed: (upto) => {
          expect(upto, "nothing is told twice as if it were new").toBeGreaterThan(known.upto);
          known.upto = upto;
          heard.push(upto);
        },
        afresh: (upto) => {
          known.from ??= upto;
          known.upto = upto;
          states.push("afresh");
        },
        access: () => undefined,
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
    return { heard, known, news, see, space, states };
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
  // A browser opens at most six connections, so the others must not hold one.
  expect([server.lines.size, server.waits.size]).toEqual([1, 0]);
  const { asked } = server;
  server.write();
  await pass(100);
  expect(tabs[0]?.heard).toEqual([1]);
  await pass(60_000);
  expect(server.asked, "a line that works needs no question").toBe(asked);

  // Another tab comes into sight, and learns what it missed.
  tabs[0]?.see(false);
  tabs[5]?.see(true);
  await pass(2_000);
  server.write();
  await pass(2_000);
  expect(tabs[5]?.known.upto).toBe(2);
  expect(server.lines.size).toBe(1);
});

test("one line serves tabs of two spaces", async () => {
  const { open, pass, server } = world({ hasLocks: true, spaces: ["tea", "shop"] });
  const [tea, shop, late] = [open(), open(true, "shop"), open(true, "shop")];
  await pass(1_000);
  server.write("shop");
  await pass(100);
  expect([tea.heard, shop.heard, late.heard]).toEqual([[], [1], [1]]);
  // The tab with the line closes, and the next one goes on for all.
  tea.news.end();
  server.write("shop");
  await pass(3_000);
  expect([shop.known.upto, late.known.upto]).toEqual([2, 2]);
  expect([server.lines.size, server.waits.size]).toEqual([1, 0]);
});

test("a person who is taken out of one space goes on in the other", async () => {
  const { open, pass, server } = world({ hasLocks: true, spaces: ["tea", "shop"] });
  const [tea, shop] = [open(), open(true, "shop")];
  await pass(1_000);
  server.takesOut("tea");
  await pass(3_000);
  expect([tea.states.at(-1), shop.states]).toEqual(["ended", ["afresh"]]);
  server.write("shop");
  await pass(3_000);
  expect(shop.known.upto).toBe(1);
  expect(server.lines.size).toBe(1);
});

test.each([true, false])("a tab that was hidden asks for all that it missed, with locks: %s", async (hasLocks) => {
  const { browser, open, pass, server } = world({ hasLocks });
  // With locks, another tab has the line, and its words get lost.
  if (hasLocks) open(false);
  const tab = open();
  await pass(1_000);
  tab.see(false);
  await pass(1_000);
  expect(server.lines.size).toBe(hasLocks ? 1 : 0);
  browser.losesWords = true;
  for (let at = 0; at < 450; at++) server.write();
  await pass(60_000);
  expect(tab.heard).toEqual([]);
  tab.see(true);
  await pass(1_000);
  expect(tab.known.upto).toBe(450);
});

test("when the tab with the line closes, another one goes on and nothing is lost", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const [first, second] = [open(), open()];
  await pass(1_000);
  server.write();
  await pass(100);
  first.news.end();
  server.write();
  await pass(5_000);
  expect(second.heard).toEqual([1, 2]);
  expect(first.heard).toEqual([1]);
  expect(second.states, "and nothing was read twice").toEqual(["afresh"]);
  expect(server.lines.size).toBe(1);
});

/// Scenario: web-client: A network holds the line back
test("a line that passes nothing on is noticed within 20 seconds", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tab = open();
  await pass(1_000);
  server.isHeldBack = true;
  server.write();
  await pass(20_000);
  expect(tab.states.at(-1)).toBe("away");
  server.isHeldBack = false;
  await pass(16_000);
  expect(tab.states.at(-1)).toBe("answers");
  expect(tab.known.upto).toBe(1);
});

/// Scenario: web-client: A network holds the line back
test.each(["held back", "too many"])("where no line comes through, it asks and waits, and later tries again: %s", async (why) => {
  const { open, pass, server } = world({ hasLocks: true });
  if (why === "too many") server.isBusy = true;
  else server.isHeldBack = "lines";
  const tab = open();
  await pass(10_000);
  expect([server.lines.size, server.waits.size]).toEqual([0, 1]);
  server.write();
  await pass(100);
  expect(tab.known.upto).toBe(1);
  expect(tab.states).toEqual(["afresh"]);
  server.isBusy = server.isHeldBack = false;
  await pass(90_000);
  expect([server.lines.size, server.waits.size]).toEqual([1, 0]);
  server.write();
  await pass(100);
  expect(tab.known.upto).toBe(2);
});

test("a change that got lost between tabs is found with the next beat", async () => {
  const { browser, open, pass, server } = world({ hasLocks: true });
  const [, second] = [open(), open()];
  await pass(1_000);
  browser.losesWords = true;
  server.write();
  await pass(100);
  browser.losesWords = false;
  await pass(BEAT);
  expect(second.known.upto).toBe(1);
});

test("words between tabs that get lost are asked for", async () => {
  const { browser, open, pass, server } = world({ hasLocks: true });
  const [, second] = [open(), open()];
  await pass(1_000);
  browser.losesWords = true;
  server.write();
  await pass(3_000);
  expect(second.heard).toEqual([]);
  browser.losesWords = false;
  server.write();
  await pass(3_000);
  expect(second.known.upto).toBe(2);
  // With no word at all it asks by itself.
  browser.losesWords = true;
  server.write();
  await pass(2 * SILENCE);
  expect(second.known.upto).toBe(3);
});

test("a server that was put back makes every tab begin again", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tabs = [open(), open()];
  for (let at = 0; at < 3; at++) server.write();
  await pass(1_000);
  server.upto["tea"] = 1;
  server.startsAgain();
  await pass(20_000);
  for (const tab of tabs) expect([tab.states.at(-1), tab.known.upto]).toEqual(["afresh", 1]);
  server.write();
  await pass(3_000);
  for (const tab of tabs) expect(tab.known.upto).toBe(2);
});

test("a line that ends goes on after a moment, and nobody has to be told", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tab = open();
  await pass(1_000);
  server.close();
  server.write();
  await pass(500);
  expect(server.lines.size, "all browsers at once would be too much").toBe(0);
  await pass(1_000);
  expect(tab.heard).toEqual([1]);
  expect(tab.states).toEqual(["afresh"]);
});

test("without a login nothing is asked any more", async () => {
  const { open, pass, server } = world({ hasLocks: true });
  const tabs = [open(), open()];
  await pass(1_000);
  server.isSignedIn = false;
  server.close();
  await pass(60_000);
  for (const tab of tabs) expect(tab.states.filter((state) => state === "ended")).toHaveLength(1);
  const { asked } = server;
  await pass(60_000);
  expect([server.lines.size, server.waits.size, server.asked]).toEqual([0, 0, asked]);
});

/// Scenario: web-client: Eight tabs are open
test("every tab in sight ends with every change, in 500 orders", async () => {
  for (let seed = 1; seed <= 500; seed++) {
    const below = chance(seed * 7_919);
    const spaces = ["tea", "shop"];
    const { browser, open, pass, server } = world({ hasLocks: seed % 2 === 0, spaces });
    const tabs: ReturnType<typeof open>[] = [];
    for (let step = 0; step < 40; step++) {
      const what = below(12);
      if (what < 3) server.write(spaces[below(2)]);
      if (what === 3 && tabs.length < 6) tabs.push(open(below(2) === 0, spaces[below(2)]));
      if (what === 4) tabs[below(tabs.length || 1)]?.see(below(2) === 0);
      if (what === 5 && tabs.length > 1) tabs.splice(below(tabs.length), 1)[0]?.news.end();
      if (what === 6) server.goesDown(below(3) === 0);
      if (what === 7) browser.losesWords = below(3) === 0;
      if (what === 8) server.startsAgain();
      if (what === 9) server.isHeldBack = below(3) === 0;
      if (what === 10) server.isBusy = below(2) === 0;
      if (what === 11) server.close();
      await pass(below(4_000));
    }
    server.goesDown(false);
    server.isBusy = server.isHeldBack = browser.losesWords = false;
    for (const tab of tabs) tab.see(true);
    await pass(90_000);
    for (const { known, space, states } of tabs) {
      expect(known.upto, `${seed}`).toBe(server.upto[space]);
      expect(["afresh", "answers"], `${seed}`).toContain(states.at(-1));
    }
    // And from here on by the line alone.
    for (const space of spaces) server.write(space);
    await pass(1_000);
    for (const { known, space } of tabs) expect(known.upto, `${seed}`).toBe(server.upto[space]);
  }
});

/** Tabs that heard nothing for so long that the next try is far away. The last one has no line of its own if there are locks. */
async function longAway(hasLocks: boolean, count = 1) {
  const all = world({ hasLocks });
  const tabs = Array.from({ length: count }, () => all.open());
  await all.pass(1_000);
  all.server.goesDown(true);
  await all.pass(58_000);
  const tab = tabs.at(-1);
  if (!tab) throw new Error("no tab");
  expect(tab.states.at(-1)).toBe("away");
  const { asked } = all.server;
  // Nobody asks in the next moment by itself.
  await all.pass(500);
  expect(all.server.asked).toBe(asked);
  return { ...all, tab, asked };
}

test.each([
  ["one tab without locks", false, 1],
  ["the tab with the line", true, 1],
  ["a tab beside it", true, 2],
])("any answer says that the server is back, and the news are asked for once and at once: %s", async (_name, hasLocks, count) => {
  const { asked, pass, server, tab } = await longAway(hasLocks, count);
  server.goesDown(false);
  server.write();
  for (let one = 0; one < 10; one++) tab.news.answered();
  expect(tab.states.at(-1), "at once, before anything is drawn").toBe("answers");
  await pass(100);
  expect([server.asked - asked, tab.known.upto]).toEqual([1, 1]);
  expect(tab.states.filter((one) => one === "away")).toHaveLength(1);
  // From here on nothing is different.
  await pass(20_000);
  expect(server.lines.size).toBe(1);
});

test("if the news fail again, the word is back, and they wait as long as before", async () => {
  const { asked, pass, server, tab } = await longAway(false);
  for (let one = 0; one < 10; one++) tab.news.answered();
  await pass(100);
  expect([server.asked - asked, tab.states.at(-1)]).toEqual([1, "away"]);
  await pass(14_000);
  expect(server.asked - asked, "it does not begin with short pauses").toBe(1);
  await pass(2_000);
  expect(server.asked - asked).toBe(2);
});

test("while the news come, an answer asks for nothing", async () => {
  const { open, pass, server } = world({ hasLocks: false });
  const tab = open();
  await pass(1_000);
  const { asked } = server;
  tab.news.answered();
  await pass(5_000);
  expect([server.asked, tab.states]).toEqual([asked, ["afresh"]]);
});
