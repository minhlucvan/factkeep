import { afterEach, expect, test, vi } from "vitest";

import type { Tab } from "./news.ts";
import type { Me } from "./shapes.ts";
import { Space } from "./space.ts";
import { Wire } from "./wire.ts";

const open: BroadcastChannel[] = [];
const spaces: Space[] = [];
afterEach(() => {
  for (const one of spaces.splice(0)) one.end();
  for (const one of open.splice(0)) one.close();
});

const ana = { workspace: "tea", title: "Tea", name: "people/ana", role: "manage" } as Me;

/** A tab, and a server that holds a question for news until something is `written`. */
function tab(now = { upto: 3, who: "people/ana" as string | null, left: false }) {
  const asked: string[] = [];
  const holds: (() => void)[] = [];
  const sight: (() => void)[] = [];
  const say = (status: number, said: unknown) => new Response(JSON.stringify(said), { status });
  const wire = new Wire("", async (path, how) => {
    asked.push(String(path));
    if (now.left) return say(404, { code: "no_space", message: "you are not in it" });
    if (!now.who) return say(401, { code: "no_key", message: "your key has ended" });
    if (String(path).startsWith("/s/tea/api/activity")) return say(200, { changed: [], since: 0, total: 0, upto: now.upto });
    if (path === "/s/tea/v1/me") return say(200, { ...ana, name: now.who });
    if (path === "/s/tea/v1/members/role") return say(200, {});
    if (path !== "/s/tea/v1/team/changed") return say(200, { from: now.upto });
    const { since } = JSON.parse(String(how?.body)) as { since: number };
    if (since >= now.upto) {
      await new Promise<void>((done, fail) => {
        holds.push(done);
        how?.signal?.addEventListener("abort", () => fail(new Error("stopped")));
      });
    }
    return now.who ? say(200, { changed: [], upto: now.upto, more: false }) : say(401, { code: "no_key", message: "ended" });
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
    for (const go of holds.splice(0)) go();
  };
  const turns = (isSeen: boolean) => {
    look.isSeen = isSeen;
    for (const tell of [...sight]) tell();
  };
  return { asked, now, space, written, comesIntoSight: () => turns(true), leavesSight: () => turns(false) };
}

const seen = (space: Space, question: string) => {
  space.answers.watch(question, () => {});
  return () => space.answers.read(question);
};

test("it names the space in each question, whatever stands in the address", async () => {
  const { asked, space } = tab();
  const list = seen(space, "/api/pages");
  await vi.waitFor(() => expect(list()).toMatchObject({ state: "fresh", answer: { value: { from: 3 } } }));
  expect(asked.every((path) => path.startsWith("/s/tea/"))).toBe(true);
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
