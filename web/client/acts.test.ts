import { expect, test } from "vitest";

import { Acts, type Reply } from "./acts.ts";
import { chance } from "./chance.ts";
import { Records } from "./records.ts";

type Page = Record<string, string>;
type Set = { field: string; was: string; now: string } | { yes: number };

/** A server that does each number once, and refuses a value that somebody else changed. */
class Server {
  at = 1;
  versions: Page[] = [{}, { price: "1", place: "a" }];
  #done = new Map<string, Reply>();
  /** Who changed what, in order. */
  wrote: string[] = [];

  get version(): number {
    return this.versions.length - 1;
  }
  get page(): Page {
    return this.versions.at(-1)!;
  }

  write(by: string, field: string, now: string): Reply {
    this.versions.push({ ...this.page, [field]: now });
    this.wrote.push(`${by} ${field}=${now}`);
    return { kind: "done", version: this.version, at: ++this.at };
  }

  take(number: string, change: Set): Reply {
    const before = this.#done.get(number);
    if (before) return before;
    if ("yes" in change) return { kind: "done", version: this.version, at: ++this.at };
    if (this.page[change.field] !== change.was) return { kind: "clash", version: this.version, at: this.at };
    const reply = this.write("me", change.field, change.now);
    this.#done.set(number, reply);
    return reply;
  }
}

type Line = { ask: () => Reply; give: (reply: Reply) => void; lose: () => void };

function stage() {
  const server = new Server();
  const line: Line[] = [];
  const timers: (() => void)[] = [];
  const records = new Records<Page>();
  const acts = new Acts<Page, Set>(
    records,
    {
      send: (number, _id, change) =>
        new Promise((give, fail) => line.push({ ask: () => server.take(number, change), give, lose: () => fail(new Error()) })),
      apply: (page, change) => ("yes" in change ? { ...page, approved: "yes" } : { ...page, [change.field]: change.now }),
      isShownEarly: (change) => !("yes" in change),
    },
    (_wait, run) => void timers.push(run),
  );
  const settle = async () => {
    for (let turn = 0; turn < 4; turn++) await Promise.resolve();
  };
  const load = () => records.take({ id: "tea", version: server.version, at: server.at, value: server.page });
  /** The first answer comes through. */
  const arrive = async () => {
    const one = line.shift()!;
    one.give(one.ask());
    await settle();
  };
  /** The server does it, and nobody hears of it. */
  const lose = async () => {
    const one = line.shift()!;
    one.ask();
    one.lose();
    await settle();
  };
  const set = (field: string, now: string) => acts.send("tea", { field, was: acts.shown("tea")![field]!, now });
  load();
  return { acts, arrive, line, load, lose, records, server, set, settle, timers };
}

/// Scenario: web-client: The answer is lost
test("a change whose answer was lost is stored once", async () => {
  const { acts, arrive, load, lose, server, set, timers } = stage();
  set("price", "2");
  expect(acts.shown("tea")).toMatchObject({ price: "2" });
  await lose();
  expect(acts.of("tea")[0]!.state).toBe("lost");
  timers.shift()!();
  await arrive();
  expect(server.wrote).toEqual(["me price=2"]);
  expect(acts.waiting).toEqual([]);
  // The text is not here yet, and the page already shows it.
  expect(acts.shown("tea")).toMatchObject({ price: "2" });
  load();
  expect(acts.of("tea")).toEqual([]);
  expect(acts.shown("tea")).toMatchObject({ price: "2" });
});

/// Scenario: web-client: A yes on a slow line
test("a yes is sent and not shown as done", async () => {
  const { acts, arrive } = stage();
  acts.send("tea", { yes: 1 });
  expect(acts.of("tea")[0]!.state).toBe("sending");
  expect(acts.waiting).toHaveLength(1);
  expect(acts.shown("tea")).not.toHaveProperty("approved");
  await arrive();
  expect(acts.waiting).toHaveLength(0);
});

/// Scenario: web-client: Several changes to one page
test("three changes while the first is on its way arrive in that order", async () => {
  const { acts, arrive, line, server, set } = stage();
  for (const price of ["2", "3", "4"]) set("price", price);
  expect(line).toHaveLength(1);
  expect(acts.shown("tea")).toMatchObject({ price: "4" });
  for (let turn = 0; turn < 3; turn++) await arrive();
  expect(server.wrote).toEqual(["me price=2", "me price=3", "me price=4"]);
  expect(acts.waiting).toEqual([]);
});

/// Scenario: web-client: Someone was faster on the same part
test("a conflict keeps both until the person chose, and other pages go on", async () => {
  const { acts, arrive, line, load, server, set } = stage();
  server.write("other", "price", "9");
  const number = set("price", "2");
  set("place", "b");
  await arrive();
  load();
  expect(acts.of("tea")[0]).toMatchObject({ state: "clash", version: 2, change: { now: "2" } });
  // Theirs is in the page, and mine is beside it.
  expect(acts.shown("tea")).toMatchObject({ price: "9", place: "b" });
  expect(line, "it is not sent again by itself").toHaveLength(0);
  acts.send("milk", { yes: 1 });
  expect(line).toHaveLength(1);
  await arrive();
  acts.choose(number, { field: "price", was: "9", now: "2" });
  await arrive();
  await arrive();
  expect(server.wrote).toEqual(["other price=9", "me price=2", "me place=b"]);
  expect(acts.waiting).toEqual([]);
});

test("choosing theirs throws mine away, and what waited goes on", async () => {
  const { acts, arrive, server, set } = stage();
  server.write("other", "price", "9");
  const number = set("price", "2");
  set("place", "b");
  await arrive();
  acts.choose(number);
  await arrive();
  expect(server.page).toMatchObject({ price: "9", place: "b" });
});

test("a refusal says why, leaves the page and does not hold up the next change", async () => {
  const { acts, arrive, line, server, set, settle } = stage();
  const number = set("price", "2");
  set("place", "b");
  line.shift()!.give({ kind: "refused", why: "you may only read here" });
  await settle();
  expect(acts.of("tea")[0]).toMatchObject({ state: "refused", why: "you may only read here" });
  expect(acts.shown("tea")).toMatchObject({ price: "1", place: "b" });
  await arrive();
  expect(server.wrote).toEqual(["me place=b"]);
  acts.dismiss(number);
  expect(acts.waiting).toEqual([]);
});

test("forgetting says how many were not stored, and nothing is sent after it", async () => {
  const { acts, line, lose, set, timers } = stage();
  set("price", "2");
  set("place", "b");
  await lose();
  expect(acts.forget()).toBe(2);
  timers.shift()!();
  expect(line).toHaveLength(0);
  expect(acts.of("tea")).toEqual([]);
});

test("what waited is made to fit on what the first change became", async () => {
  const seen: unknown[] = [];
  const line: ((reply: Reply) => void)[] = [];
  const acts = new Acts<string, string>(new Records<string>(), {
    send: (_number, _id, change) => new Promise((give) => void (seen.push(change), line.push(give))),
    apply: (_page, change) => change,
    isShownEarly: () => true,
    follow: (change, before, version) => `${change} on ${before} as ${version}`,
  });
  acts.send("tea", "one");
  acts.send("tea", "two");
  line.shift()!({ kind: "done", version: 5, at: 7 });
  await Promise.resolve();
  expect(seen).toEqual(["one", "two on one as 5"]);
});

test("each change is stored once and in order, in 10,000 orders with lost answers and other people", async () => {
  let clashes = 0;
  for (let seed = 1; seed <= 10_000; seed++) {
    const below = chance(seed * 15_485_863);
    const { acts, arrive, line, load, lose, server, set, timers } = stage();
    const mine: string[] = [];
    const change = () => {
      const field = below(3) === 0 ? "place" : "price";
      const now = `${field} ${mine.length}`;
      set(field, now);
      mine.push(`me ${field}=${now}`);
    };
    const step = async (what: number) => {
      if (what === 0 && mine.length < 5) change();
      if (what === 1 && below(4) === 0) server.write("other", "place", `other ${server.at}`);
      if (what === 2) load();
      if (what === 3 && line.length > 0) await lose();
      if (what === 4) timers.shift()?.();
      if (what > 4 && line.length > 0) await arrive();
      expect(line.length, `${seed}: two on their way`).toBeLessThanOrEqual(1);
    };
    for (let turn = 0; turn < 16; turn++) await step(below(7));
    for (let turn = 0; turn < 60 && acts.waiting.length > 0; turn++) {
      const clash = acts.of("tea").find((act) => act.state === "clash");
      if (clash && "now" in clash.change) {
        clashes++;
        expect(clash.change.field, `${seed}: only the others changed the place`).toBe("place");
        acts.choose(clash.number, { ...clash.change, was: server.page["place"]! });
      }
      await step(line.length > 0 ? 5 : 4);
    }
    expect(acts.waiting, `${seed}`).toEqual([]);
    expect(server.wrote.filter((one) => one.startsWith("me")), `${seed}`).toEqual(mine);
    load();
    expect(acts.of("tea"), `${seed}`).toEqual([]);
    expect(acts.shown("tea"), `${seed}`).toEqual(server.page);
  }
  expect(clashes).toBeGreaterThan(100);
});
