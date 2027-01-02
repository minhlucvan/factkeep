import { expect, test } from "vitest";

import type { AgentAsks, Few, NeedsYes, NewsLine, Today, WaitsForMe } from "../../client/shapes.ts";
import { askRow, mandateSays, mineRow, newsRow, oncePerPage, pageOfSteps, sampleRow, yesRow } from "./rows.ts";
import { needed, waitsForMe } from "../waits.ts";

const at = "2026-02-06T09:00:00Z";
const ME = "people/ana";

test("what needs a yes says who did what, and where a yes puts it", () => {
  const says = (own: Partial<NeedsYes>) => {
    const row = yesRow({ kind: "page", key: "teas/zhu", version: 2, title: "Zhu", by: "agents/writer", at, ...own }, ME);
    return [row.name, ...row.says, row.to];
  };
  expect(says({ kind: "result", key: "sys/drafts/a/may", title: "May", place: "reports/may-2" })).toEqual(["May", "writer finished it", "It goes to Reports / May 2", "/w/sys/drafts/a/may"]);
  expect(says({ kind: "result", key: "sys/drafts/a/offer", title: "Offer for Gull Point", place: "offers/offer-for-gull-point" })[2], "its name is written as in its title").toBe("It goes to Offers / Offer for Gull Point");
  expect(says({ kind: "agent", key: "agents/buyer", version: 1, title: "The buyer", by: "agents/admin" })).toEqual(["buyer", "admin prepared this agent. Is its handbook right?", "/w/agents/buyer"]);
  expect(says({ kind: "agent", key: "agents/buyer", by: "agents/admin" })).toEqual(["buyer", "admin changed its handbook. Is it still right?", "/w/agents/buyer"]);
  expect(says({ kind: "folder", key: "sys/folders/shop", version: 1, by: "agents/admin" })).toEqual(["The folder shop", "admin suggested what comes in", "/w/sys/folders/shop"]);
  expect(says({ kind: "folder", key: "sys/folders/shop" })).toEqual(["The folder shop", "writer changed what comes in", "/w/sys/folders/shop"]);
  expect(says({ kind: "playbook", key: "playbooks/month", version: 1, title: "Each month" })).toEqual(["Each month", "writer wrote this playbook", "/pages/playbooks/month"]);
  expect(says({ kind: "rule", key: "policies/travel", version: 1, title: "Travel" })).toEqual(["Travel", "writer wrote this for all agents. Is it right?", "/pages/policies/travel"]);
  expect(says({})).toEqual(["Zhu", "writer changed it after a yes", "/pages/teas/zhu"]);
  expect(says({ folder: "sys/folders/shop" })).toEqual(["Zhu", "It changed in the folder shop, after a yes", "/pages/teas/zhu"]);
  expect(says({ folder: "sys/folders/shop", trashed: true })).toEqual(["Zhu", "It went to the trash, as in the folder shop", "/pages/teas/zhu"]);
  expect(says({ by: ME, trashed: true })).toEqual(["Zhu", "You moved it to the trash", "/pages/teas/zhu"]);
  expect(says({ by: ME, trashed: true, asks: "trash" })).toEqual(["Zhu", "You want to put it in the trash", "/pages/teas/zhu"]);
  expect(says({ by: ME, asks: "back" })).toEqual(["Zhu", "You want to bring it back from the trash", "/pages/teas/zhu"]);
  expect(says({ by: null })[1]).toBe("Someone changed it after a yes");
});

test("a check that waits says what it asks, and leads to its kind", () => {
  const one: NeedsYes = { kind: "check", key: "types/seed/collection.views", version: 3, title: "Seed", by: "agents/sorter", at, checks: ["A harvest comes after the sowing."] };
  const row = yesRow(one, ME);
  expect([row.name, ...row.says, row.to]).toEqual(["Seed", "sorter wrote a check: “A harvest comes after the sowing.”", "/pages/types/seed"]);
  expect(yesRow({ ...one, checks: ["One.", "Two."] }, ME).says).toEqual(["sorter wrote 2 checks: “One.”, “Two.”"]);
});

test("what a mandate did and left says so", () => {
  const stopped: NeedsYes = { kind: "stopped", key: "shop/market/tea", version: 3, title: "tea", by: "agents/reader", at, why: "it moved by 40 percent, and 20 percent is the limit" };
  expect(yesRow(stopped, ME).says).toEqual(["reader changed it, and it waits: it moved by 40 percent, and 20 percent is the limit"]);
  // What has no title of its own is called as at the side.
  expect(yesRow({ ...stopped, key: "shop/market/blue-lake", title: "blue-lake" }, ME).name).toBe("Blue lake");
  expect(yesRow({ ...stopped, title: "eBooks" }, ME).name, "what a person wrote stays").toBe("eBooks");
  const mandate = yesRow({ kind: "mandate", key: "mandates/tea-prices", version: 1, title: "tea-prices", by: "agents/admin", at }, ME);
  expect([mandate.name, ...mandate.says, mandate.to]).toEqual(["Tea prices", "admin asks to do something without asking you", "/trust/tea-prices"]);
  expect(yesRow({ kind: "mandate", key: "mandates/tea-prices", version: 1, title: "Prices from Harbour Roast", by: "agents/admin", at }, ME).name).toBe("Prices from Harbour Roast");
  const day = { mandate: "mandates/tea-prices", title: "Prices from Harbour Roast", day: "2026-02-06", accepted: 1_204, waits: 0, sample: 5, looked: 1 };
  expect(mandateSays(day)).toEqual(["1,204 changes done without asking you"]);
  expect(mandateSays({ ...day, accepted: 1, waits: 2, paused: { by: ME, at, why: "I look first" }, until: "2026-02-20" })).toEqual(["1 change done without asking you", "2 changes wait for you", "It is paused: I look first", "until 20 Feb 2026"]);
  expect(mandateSays({ ...day, accepted: 0, waits: 1, without_giver: "Ben may no longer approve here" })).toContain("Ben may no longer approve here");
  expect(sampleRow({ key: "shop/market/tea", version: 2, title: "tea", at, mandate: day.mandate, under: day.title })).toMatchObject({ says: ["Accepted under Prices from Harbour Roast"], to: "/pages/shop/market/tea" });
});

test("a row has the sign of its page, and a draft that of the page that it changes", () => {
  const one: NeedsYes = { kind: "result", key: "sys/drafts/a/may", version: 1, title: "May", at, place: "reports/may", looks: { "reports/may": { icon: "leaf" } } };
  const side = yesRow({ ...one, kind: "page", key: "reports/may", place: null }, ME).look;
  expect(yesRow(one, ME).look).toEqual(side);
  expect(side.sign).toBe("leaf");
  expect(yesRow({ ...one, looks: {} }, ME).look.sign).toBe("doc");
});

test("a question stands there in the words of the agent", () => {
  const line = { key: "sys/tasks/a", version: 2, title: "North", asked_by: ME, for: "agents/writer", changed_at: at, is: "waits" } as const;
  expect(askRow({ ...line, state: { waiting: "Which money?" } }, ME)).toMatchObject({ name: "Which money?", says: [], about: "About North", by: "writer", at, to: "/t/a" });
  const long = askRow({ ...line, for: null, state: { waiting: "x".repeat(500) } } as AgentAsks, ME);
  expect([long.name.length, long.by]).toEqual([401, "An agent"]);
  expect(askRow({ ...line, state: "open" }, ME)).toMatchObject({ name: "North", says: [] });
});

test("what is new says what is there now, and beside it who did it and when", () => {
  const says = (one: NewsLine) => {
    const row = newsRow(one, ME);
    return [row.name, ...row.says, row.by, row.to];
  };
  const page = (version: number, own = {}): NewsLine => ({ kind: "page", page: { key: "teas/zhu", version }, title: "Zhu", by: "people/ben", at, ...own });
  expect(says(page(1))).toEqual(["Zhu", "Made the page", "Ben", "/pages/teas/zhu"]);
  expect(says(page(2))).toEqual(["Zhu", "Changed the page", "Ben", "/pages/teas/zhu"]);
  expect(says(page(2, { by: ME }))[2]).toBe("You");
  const price = { name: "price", was: "1.20", now: "1.50" };
  const [left, note, gone] = [{ name: "left", was: "26", now: "20" }, { name: "note", was: null, now: "Fresh" }, { name: "old-name", was: "Zu", now: null }];
  expect(says(page(2, { changed: { values: [left, price], more: 0, text: false } }))).toEqual(["Zhu", "Left 20, was 26", "Price 1.50, was 1.20", "Ben", "/pages/teas/zhu"]);
  const stock = { name: "stock", called: "Grams left", type: "number", unit: "g", was: "310", now: "140" };
  expect(newsRow(page(2, { changed: { values: [stock], more: 0, text: false } }), ME).says).toEqual(["Grams left 140\u00a0g, was 310\u00a0g"]);
  expect(newsRow(page(2, { changed: { values: [note, gone], more: 3, text: true } }), ME).says).toEqual(["Note Fresh", "Old name taken away, was Zu", "And 3 more", "Edited the text"]);
  expect(says(page(2, { page: { key: "agents/buyer", version: 2 }, changed: { values: [price], more: 0, text: false } })).slice(1, 3)).toEqual(["Changed its handbook", "Price 1.50, was 1.20"]);
  expect(says(page(2, { trashed: true }))).toEqual(["Zhu", "Moved it to the trash", "Ben", "/pages/teas/zhu"]);
  expect(says(page(1, { page: { key: "agents/buyer", version: 1 } }))).toEqual(["buyer", "Wrote its handbook", "Ben", "/w/agents/buyer"]);
  expect(says(page(2, { page: { key: "sys/folders/shop", version: 2 } }))).toEqual(["The folder shop", "Changed what comes in", "Ben", "/w/sys/folders/shop"]);
  expect(says({ kind: "answer", page: { key: "teas/zhu", version: 3 }, question: "sys/tasks/q", by: "agents/writer", at, called: { "teas/zhu": "Zhu" } })).toEqual(["Zhu", "Answered your question", "writer", "/pages/teas/zhu#sys/tasks/q"]);
  const folder = (pages: number, changed = 0, trashed = 0): NewsLine => ({ kind: "folder", folder: "sys/folders/shop", pages, at, changed, trashed });
  expect(says(folder(1_174))).toEqual(["The folder shop", "Brought in 1,174 pages", null, "/w/sys/folders/shop"]);
  expect(says(folder(6, 2, 1))[1]).toBe("Brought in 3 pages, and 2 pages changed, and 1 page went to the trash");
  expect(says(folder(2, 2))[1]).toBe("2 pages changed");
  expect(says(folder(1, 0, 1))[1]).toBe("1 page went to the trash");
});

test("what others did in a work is one line, with the step in words", () => {
  const work = (own: object): NewsLine => ({ kind: "work", run: "sys/runs/a", page: { key: "work-release/release-14", version: 1 }, title: "Release 14", what: "done", by: "agents/checker", at, ...own });
  const row = newsRow(work({ step: "step-3", doing: "Writes in plain words what is new", why: "It is short." }), ME);
  expect(row).toMatchObject({ id: "sys/runs/a", name: "Release 14", says: ["Finished step 3: Writes in plain words what is new"], by: "checker", to: "/pages/work-release/release-14", look: { sign: "list", tone: "blue" } });
  const says = (own: object) => newsRow(work(own), ME).says[0];
  expect(says({ what: "signed", step: "step-5", doing: "Signs it", by: "people/ben" })).toBe("Signed it");
  expect(says({ what: "sent_back", step: "step-2", to: "step-1", why: "Milk costs 1.20 on the site" })).toBe("Sent it back to step 1: Milk costs 1.20 on the site");
  expect(says({ what: "given", step: "step-2", to: "agents/checker" })).toBe("Gave step 2 to checker");
  expect(says({ what: "started" })).toBe("Started it");
  expect(says({ what: "stopped", why: "We wait" })).toBe("Stopped it: We wait");
});

test("only what waits for a yes hides its time", () => {
  expect(yesRow({ kind: "page", key: "teas/zhu", version: 2, title: "Zhu", at }, ME).isTimeless).toBe(true);
  expect(newsRow({ kind: "folder", folder: "sys/folders/shop", pages: 1, at }, ME).isTimeless).toBeUndefined();
});

test("a step that waits for this person says which one, and leads to the work", () => {
  const work: WaitsForMe = { run: "sys/runs/a", page: { key: "handbook/release/release-14", version: 1 }, title: "Release 14", stage: "waits", step: "step-4", doing: "Reads all of it and signs it", who: ME, is_yes: true, at };
  expect(mineRow(work)).toMatchObject({ id: "sys/runs/a", name: "Release 14", says: ["Waits for you: Reads all of it and signs it"], to: "/pages/handbook/release/release-14", look: { sign: "list", tone: "blue" }, isTimeless: true });
  expect(mineRow({ ...work, why: "nobody has this step" }).about).toBe("nobody has this step");
  const { doing: _, ...silent } = work;
  expect(mineRow(silent).says).toEqual(["Waits for you"]);
});

test("steps that were read ask whether they are right, and never lead to where they are kept", () => {
  const steps: NeedsYes = { kind: "steps", key: "sys/steps/f1042-k9f2a7qx3m", version: 1, title: "How we release", by: "people/ben", at };
  expect(pageOfSteps(steps)).toBe("F1042-K9F2A7QX3M");
  expect(pageOfSteps({ ...steps, kind: "page", key: "teas/zhu" })).toBeUndefined();
  const early = yesRow(steps, ME);
  expect([early.name, early.says, early.to]).toEqual(["How we release", ["New steps were read from the text. Are they right?"], undefined]);
  expect(yesRow(steps, ME, "handbook/release").to).toBe("/pages/handbook/release");
});

test("a step that waits for someone stands with what needs a yes, also for whoever may not approve", () => {
  const few = <One>(...list: One[]): Few<One> => ({ list, total: list.length, complete: true });
  const work: WaitsForMe = { run: "sys/runs/a", page: { key: "work/release-14", version: 1 }, title: "Release 14", stage: "waits", doing: "Signs it", at };
  const page: NeedsYes = { kind: "page", key: "teas/zhu", version: 2, title: "Zhu", at: "2026-02-07T09:00:00Z" };
  const day: Today = { yes: few(page), mine: { ...few(work), total: 3 }, upto: 4, complete: true };
  const names = (decides: boolean) => needed(day, decides).list.map(({ title }) => title);
  expect([names(true), needed(day, true).total, needed(day, true).complete]).toEqual([["Release 14", "Zhu"], 4, true]);
  expect([names(false), needed(day, false).total]).toEqual([["Release 14"], 3]);
  expect(waitsForMe(day, false)).toBe(3);
  expect(waitsForMe({ yes: few(page), mine: few<WaitsForMe>(), upto: 4, complete: true }, false)).toBe(0);
  expect(waitsForMe({ upto: 4, complete: true }, true)).toBe(0);
});

/// Scenario: web-pages: A page with a new text and new steps
test("a page whose text changed and whose steps wait stands there once", () => {
  const steps: NeedsYes = { kind: "steps", key: "sys/steps/f1-a", version: 2, title: "How we release", by: "agents/writer", at };
  const text: NeedsYes = { kind: "page", key: "handbook/release", version: 3, title: "How we release", by: "agents/writer", at };
  const other: NeedsYes = { ...text, key: "handbook/photos", title: "Photos" };
  const few: Few<NeedsYes | WaitsForMe> = { list: [text, other, steps], total: 5, complete: true };
  const pageOf = (id: string) => (id === "F1-A" ? "handbook/release" : undefined);
  const once = oncePerPage(few, pageOf);
  expect([once.total, once.list.map((one) => ("key" in one ? one.key : ""))]).toEqual([4, ["sys/steps/f1-a", "handbook/photos"]]);
  expect(yesRow(once.list[0] as NeedsYes, ME, "handbook/release")).toMatchObject({ name: "How we release", to: "/pages/handbook/release", says: ["New steps were read from the text. Are they right?", "writer changed it after a yes"] });
  // As long as nobody knows of which page the steps are, both stand there.
  expect(oncePerPage(few, () => undefined)).toEqual(few);
});

/// Scenario: task-plans: An agent plans a job
test("a plan that waits is one line, with what is in it, and leads to its page", () => {
  const one: NeedsYes = { kind: "plan", key: "spring-fair/plan", version: 1, title: "Plan: ready for the spring fair", by: "agents/events", at, task: "sys/tasks/fair", steps: 4, questions: 1 };
  expect(yesRow(one, ME)).toMatchObject({ name: "Plan: ready for the spring fair", says: ["events wrote it, 4 steps and one question"], to: "/pages/spring-fair/plan" });
  expect(yesRow({ ...one, version: 3, questions: 0 }, ME).says).toEqual(["events changed it, 4 steps"]);
  // A server that does not count says who wrote it.
  const { steps: _, questions: __, ...bare } = one;
  expect(yesRow({ ...bare, steps: undefined } as NeedsYes, ME).says).toEqual(["events wrote it"]);
});
