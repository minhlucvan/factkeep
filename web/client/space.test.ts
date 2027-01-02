import { Watchers } from "./watchers.ts";
import { afterEach, expect, test, vi } from "vitest";

import { keepMacros } from "./kept.ts";
import type { Tab } from "./news.ts";
import type { Me, NewsEvent } from "./shapes.ts";
import { Space } from "./space.ts";
import { Wire } from "./wire.ts";

const open: BroadcastChannel[] = [];
const spaces: Space[] = [];
afterEach(() => {
  for (const one of spaces.splice(0)) one.end();
  for (const one of open.splice(0)) one.close();
});

const kept = (isSaved: boolean) => {
  const watchers = new Watchers();
  return { isSaved, now: vi.fn(), forget: vi.fn(), watch: (tell: () => void) => watchers.add("", tell), tell: () => watchers.tell("") };
};
const ana = { workspace: "tea", title: "Tea", name: "people/ana", role: "manage" } as Me;

/** A tab, and a server with an open line, on which it says what is `written`. */
function tab(now = { upto: 3, who: "people/ana" as string | null, left: false, out: false, away: undefined as "all" | "news" | "proxy" | undefined }) {
  const asked: string[] = [];
  const lines = new Set<(event: NewsEvent) => void>();
  const ends = new Set<() => void>();
  const sight: (() => void)[] = [];
  const say = (status: number, said: unknown) => new Response(JSON.stringify(said), { status });
  const wire = new Wire("", async (path, how) => {
    asked.push(String(path));
    if (now.away === "all" || (now.away && path === "/v1/news")) throw new TypeError("no line");
    // Something before the server speaks in its place.
    if (now.away === "proxy") return say(502, { message: "bad gateway" });
    if (now.left) return say(404, { code: "no_space", message: "you are not in it" });
    if (now.out) return say(403, { code: "out", message: "you are not in the team" });
    if (!now.who) return say(401, { code: "no_key", message: "your key has ended" });
    if (String(path).startsWith("/s/tea/api/activity")) return say(200, { changed: [], since: 0, total: 0, upto: now.upto });
    if (path === "/s/tea/v1/me") return say(200, { ...ana, name: now.who });
    if (path === "/s/tea/v1/members/role") return say(200, {});
    if (path !== "/v1/news") return say(200, { from: now.upto });
    const line = new ReadableStream<Uint8Array>({
      start: (told) => {
        const tell = (event: NewsEvent) => told.enqueue(new TextEncoder().encode(`event: ${event.event}\nid: ${now.upto}\ndata: ${JSON.stringify(event)}\n\n`));
        tell({ event: "hello", spaces: [{ space: "tea", role: ana.role, upto: now.upto }] });
        lines.add(tell);
        const end = () => {
          lines.delete(tell);
          ends.delete(end);
          told.error(new Error("broken"));
        };
        ends.add(end);
        how?.signal?.addEventListener("abort", () => {
          lines.delete(tell);
          ends.delete(end);
          told.error(new Error("stopped"));
        });
      },
    });
    return new Response(line);
  });
  const look = { isSeen: true };
  const browser: Tab = {
    channel: (name) => {
      const channel = new BroadcastChannel(name);
      open.push(channel);
      return channel;
    },
    isSeen: () => look.isSeen,
    watchSeen: (tell) => {
      sight.push(tell);
      return () => void sight.splice(sight.indexOf(tell), 1);
    },
  };
  const space = new Space(ana, now.upto, wire, browser);
  spaces.push(space);
  const written = (upto: number) => {
    now.upto = upto;
    tells({ event: "changed", space: "tea", upto, pages: [], more: true });
  };
  const tells = (event: NewsEvent) => {
    for (const tell of lines) tell(event);
  };
  /** Every line breaks, and no new one comes. */
  const goesAway = async (how: "all" | "news" | "proxy" = "all") => {
    now.away = how;
    for (const end of [...ends]) end();
    await vi.waitFor(() => expect(space.isAway).toBe(true), 3_000);
  };
  const turns = (isSeen: boolean) => {
    look.isSeen = isSeen;
    for (const tell of [...sight]) tell();
  };
  return { asked, goesAway, now, space, tells, written, comesIntoSight: () => turns(true), leavesSight: () => turns(false) };
}

const seen = (space: Space, question: string) => {
  space.answers.watch(question, () => {});
  return () => space.answers.read(question);
};

test("it names the space in each question, whatever stands in the address", async () => {
  const { asked, space } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { value: { from: 3 } } }));
  // The news are for all spaces of the browser.
  expect(asked.filter((path) => !path.startsWith("/s/tea/"))).toEqual(["/v1/news"]);
  expect(asked.filter((path) => path === "/s/tea/api/pages"), "once is enough").toHaveLength(1);
});

test("what someone wrote brings a new answer", async () => {
  const { space, written } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await new Promise((done) => setTimeout(done, 20));
  written(4);
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { at: 4, value: { from: 4 } } }));
});

test("after the server started again all is read anew, and what is shown stays until then", async () => {
  const { asked, space, tells } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await new Promise((done) => setTimeout(done, 20));
  const shown: unknown[] = [];
  space.answers.watch("/api/pages", () => void shown.push(list()));
  tells({ event: "again", space: "tea", upto: 3 });
  await vi.waitFor(() => expect(shown).toHaveLength(2));
  expect(shown).toMatchObject([
    { state: "asking", answer: { value: { from: 3 } } },
    { state: "fresh", answer: { value: { from: 3 } } },
  ]);
  expect(asked.filter((path) => path === "/s/tea/api/pages")).toHaveLength(2);
});

test("another right is known at once, and what stands there is asked again", async () => {
  const { asked, space, tells } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await new Promise((done) => setTimeout(done, 20));
  let drawn = 0;
  space.watch(() => void drawn++);
  tells({ event: "access", space: "shop", role: "read" });
  tells({ event: "access", space: "tea", role: "read" });
  await vi.waitFor(() => expect(space.me.role).toBe("read"));
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  expect([drawn, asked.filter((path) => path === "/s/tea/api/pages").length]).toEqual([1, 2]);
});

test("many changes are one drawing for each second, and the last is not lost", async () => {
  const { asked, space, written } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await new Promise((done) => setTimeout(done, 20));
  for (let upto = 4; upto <= 40; upto++) {
    written(upto);
    await new Promise((done) => setTimeout(done, 5));
  }
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { value: { from: 40 } } }), 2_000);
  expect(asked.filter((path) => path === "/s/tea/api/pages")).toHaveLength(3);
});

test("a tab that nobody looks at asks for the news when someone does", async () => {
  const { asked, space, written, comesIntoSight, leavesSight } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await new Promise((done) => setTimeout(done, 20));
  leavesSight();
  written(4);
  await new Promise((done) => setTimeout(done, 50));
  expect(asked.filter((path) => path === "/s/tea/api/pages")).toHaveLength(1);
  comesIntoSight();
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { at: 4 } }));
});

test("an own act asks again for what it touches", async () => {
  const { asked, space } = tab();
  const list = seen(space, "/v1/members {}");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await space.act("/v1/members/role", { name: "people/ben", role: "read" }, ["/v1/members {}"]);
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  expect(asked.filter((path) => path === "/s/tea/v1/members")).toHaveLength(2);
});

test("any answer that says the login ended covers the page, and the same person comes back to it", async () => {
  const { now, space, comesIntoSight } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  now.who = null;
  await expect(space.act("/v1/members/role", {}, [])).rejects.toThrow("your key has ended");
  expect(space.access.state).toEqual({ is: "covered" });
  // Nobody signed in yet.
  comesIntoSight();
  await new Promise((done) => setTimeout(done, 20));
  expect(space.access.state).toEqual({ is: "covered" });
  now.who = "people/ana";
  now.upto = 7;
  comesIntoSight();
  await vi.waitFor(() => expect(space.access.state).toEqual({ is: "here" }));
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { value: { from: 7 } } }));
});

test("a server that was put back while the login had ended is believed", async () => {
  const { now, space, comesIntoSight } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  space.access.loginEnded();
  now.upto = 1;
  comesIntoSight();
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { at: 1, value: { from: 1 } } }));
});

test("someone else, or nobody any more, finds nothing", async () => {
  const first = tab();
  const list = seen(first.space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  first.now.who = null;
  await expect(first.space.act("/v1/x", {}, [])).rejects.toThrow();
  first.now.who = "people/ben";
  first.comesIntoSight();
  await vi.waitFor(() => expect(first.space.access.state).toMatchObject({ is: "left", why: "someone else" }));
  expect(list().answer).toBeUndefined();
});

test("whoever is taken out of the space sees nothing of it", async () => {
  const { now, space } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  now.left = true;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow();
  expect(space.access.state).toMatchObject({ is: "left", why: "no longer in" });
  expect(list().answer).toBeUndefined();
});

/** A browser that keeps what it is given. */
function browser(): Map<string, string> {
  const kept = new Map<string, string>();
  vi.stubGlobal(["local", "Storage"].join(""), {
    getItem: (name: string) => kept.get(name) ?? null,
    setItem: (name: string, value: string) => void kept.set(name, value),
    removeItem: (name: string) => void kept.delete(name),
    key: (at: number) => [...kept.keys()][at] ?? null,
    get length() { return kept.size; },
  });
  return kept;
}
const MACRO = [{ lines: [{ does: "down" }] }];

/// Scenario: keyboard: A computer that several people use
test("no macro is left when a person signs out, or when the server refuses their login", async () => {
  const kept = browser();
  for (const how of ["signs out", "refused"]) {
    const { now, space } = tab();
    keepMacros("tea people/ana", MACRO);
    keepMacros("milk people/ana", MACRO);
    kept.set("factkeep-look", "dark");
    if (how === "signs out") space.access.leave("signed out");
    else {
      now.who = null;
      await expect(space.act("/v1/x", {}, [])).rejects.toThrow();
      expect(space.access.state).toEqual({ is: "covered" });
    }
    expect([...kept.keys()], how).toEqual(["factkeep-look"]);
  }
  vi.unstubAllGlobals();
});

test("who is taken out of one space loses the macros of that one only", async () => {
  const kept = browser();
  const { now, space } = tab();
  keepMacros("tea people/ana", MACRO);
  keepMacros("milk people/ana", MACRO);
  now.left = true;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow();
  expect([...kept.keys()]).toEqual(["factkeep-macros milk people/ana"]);
  vi.unstubAllGlobals();
});

test("macros of whoever used this space here before are gone when somebody else opens it", () => {
  const kept = browser();
  keepMacros("tea people/ben", MACRO);
  keepMacros("tea people/ana", MACRO);
  keepMacros("milk people/ben", MACRO);
  tab();
  expect([...kept.keys()]).toEqual(["factkeep-macros tea people/ana", "factkeep-macros milk people/ben"]);
  vi.unstubAllGlobals();
});

test("what is saved piece by piece counts while it is not saved, and is forgotten with the space", async () => {
  const { now, space } = tab();
  const [saved, open] = [kept(true), kept(false)];
  const heard: string[] = [];
  space.watchSaved(() => heard.push(space.saved));
  space.keep("p-1", saved);
  space.keep("p-2", open);
  expect(space.saved, "nobody reads “Saved” while a text waits").toBe("not all");
  open.isSaved = true;
  open.tell();
  expect(heard).toEqual(["all"]);
  open.isSaved = false;
  expect(space.unsaved).toBe(1);
  expect(await space.access.unsaved()).toBe(1);
  now.left = true;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow();
  expect(space.access.state).toEqual({ is: "left", why: "no longer in", lost: 1 });
  expect([saved.forget, open.forget].map(({ mock }) => mock.calls.length)).toEqual([1, 1]);
  expect(space.unsaved).toBe(0);
});

test("whoever looks hears when all of their changes are on the server", async () => {
  const { space, now } = tab();
  const heard: string[] = [];
  const end = space.watchSaved(() => heard.push(space.saved));
  expect(space.saved).toBe("all");
  const [one, two] = [space.act("/v1/x", {}, []), space.act("/v1/x", {}, [])];
  expect(space.saved).toBe("on its way");
  await Promise.all([one, two]);
  expect([space.saved, ...heard]).toEqual(["all", "on its way", "all"]);
  // Words that nobody sent are not saved, and only the first letter and the last one change that.
  for (const words of ["Y", "Yes", ""]) space.words.type("tea", "answer", words);
  expect(heard.slice(2)).toEqual(["not all", "all"]);
  now.who = null;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow();
  expect(space.saved, "what the server refused is not on its way any more").toBe("all");
  end();
  space.words.type("tea", "answer", "More");
  expect(heard).toHaveLength(6);
});

test("that someone looked at a page is told by the way: nothing waits for it, and nothing says that it failed", async () => {
  const { space, asked, now } = tab();
  const heard: string[] = [];
  space.watchSaved(() => heard.push(space.saved));
  await space.looked("teas/green", 3, []);
  expect(asked).toContain("/s/tea/v1/do/page.seen");
  expect(heard).toEqual([]);
  now.left = true;
  await space.looked("teas/green", 3, []);
  expect(heard).not.toContain("on its way");
});

test("no answer is drawn beside the word that the server is away", async () => {
  const { goesAway, space } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list().state).toBe("fresh"));
  await goesAway("news");
  const drawn: boolean[] = [];
  space.answers.watch("/api/other", () => void drawn.push(space.isAway));
  await vi.waitFor(() => expect(drawn).toEqual([false]));
});

test("a no of the server is an answer, and silence or a word from something before it is none", async () => {
  const { goesAway, now, space } = tab();
  await goesAway();
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow("does not answer");
  expect(space.isAway).toBe(true);
  now.away = "proxy";
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow("bad gateway");
  expect(space.isAway).toBe(true);
  now.away = "news";
  now.left = true;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow("not in it");
  expect(space.isAway).toBe(false);
});

test("whoever signs in again after the server was away does not read that it still is", async () => {
  const { goesAway, now, space, comesIntoSight } = tab();
  await goesAway();
  // Another tab said so.
  space.access.loginEnded();
  now.away = undefined;
  comesIntoSight();
  await vi.waitFor(() => expect(space.access.state).toEqual({ is: "here" }));
  expect(space.isAway).toBe(false);
});

test("that someone is not in the team is a plain no, and ends neither the login nor the space", async () => {
  const { now, space } = tab();
  now.out = true;
  await expect(space.act("/v1/x", {}, [])).rejects.toThrow("not in the team");
  expect(space.access.state).toEqual({ is: "here" });
});
