import { expect, test } from "vitest";

import type { AgentAccessView, Agents, AgentSetup } from "../../client/shapes.ts";
import { oneClickOf, overviewNotes, withOf, withOfList, WITH } from "./one-click.ts";

type Line = Agents["agents"][number];

const line = (more: Partial<Line> = {}): Line => ({
  agent: "agents/researcher",
  approved: 1,
  seat: { place: "writes", window: false, runs: "plugins/dsh", tools: {} },
  stands: "team",
  quiet: false,
  ...more,
});
const fresh = (more: Partial<Line> = {}): Line => {
  const { approved: _, ...rest } = line({ waits: 1, ...more });
  return { ...rest, ...(more.approved !== undefined && { approved: more.approved }) } as Line;
};
const setup = (more: Partial<AgentSetup> = {}): AgentSetup => ({
  agent: "agents/researcher",
  version: 1,
  approved: 1,
  runs: true,
  builtin: true,
  handbook: "# researcher",
  beside: [],
  computer: null,
  uses: null,
  desktop: true,
  start: null,
  ...more,
});
const access = (more: Partial<AgentAccessView> = {}): AgentAccessView => ({
  agent: "agents/researcher",
  name: "researcher",
  may_manage: true,
  model: "default",
  key_ready: true,
  routes: [],
  grants: [],
  hosts: [],
  ...more,
});
const view = (more: Partial<Parameters<typeof oneClickOf>[0]> = {}) => oneClickOf({ line: line(), setup: setup(), access: access(), role: "approve", ...more });

/// Scenario: agents-as-pages: With is on every agent
test("With names Built-in, the program or Another for every agent", () => {
  expect([WITH["built-in"].name, WITH["claude-code"].name, WITH.cowork.name, WITH.codex.name, WITH.another.name]).toEqual(["Built-in", "Claude Code", "Claude Cowork", "Codex", "Another"]);
  const admin = fresh({ agent: "agents/admin", seat: { place: "writes", window: true, tools: {} } });
  expect(withOf(admin, true)).toBe("built-in");
  expect(view({ line: admin, setup: setup({ agent: "agents/admin", approved: null, runs: false, builtin: true, handbook: "# admin" }) }).with).toBe("built-in");
  // A list has no setup read: it says Built-in for a harnessed agent, the program for a window agent, and leaves a fresh
  // admin (its first pages approved, no harness yet) to the sentence of what it may do.
  expect(withOfList(admin)).toBeUndefined();
  expect(WITH[withOfList(line())!].name).toBe("Built-in");
  expect(WITH[withOfList(line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code" }))!].name).toBe("Claude Code");
  expect(withOf(line())).toBe("built-in");
  const window = line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code" });
  expect(withOf(window, false)).toBe("claude-code");
  expect(withOf({ ...window, program: "cowork" }, false)).toBe("cowork");
  expect(withOf({ ...window, program: "codex" }, false)).toBe("codex");
  expect(withOf({ ...window, program: undefined }, false)).toBe("another");
  expect(withOf({ ...window, program: "My own" }, false)).toBe("another");
  // A plugin that is not the built-in one is no Built-in.
  expect(withOf(line({ seat: { place: "writes", window: false, runs: "plugins/other", tools: {} } }), false)).toBe("another");
});

/// Scenario: agents-as-pages: The handbook is on the page before the yes
test("a new built-in agent has one button above its handbook that is the yes, and says where the words go", () => {
  const one = view({ line: fresh(), setup: setup({ approved: null }) });
  expect(one.state).toBe("Ready");
  expect(one.action).toEqual({ kind: "start", label: "Start researcher — you agree to this handbook", isMain: true });
  expect(one.other).toBeNull();
  expect(one.note).toContain("Starting researcher lets it read all pages of this space.");
  expect(one.note).toContain("What it reads is sent to DeepSeek and worked on there.");
  // None of the old questions stand there: no Mac, no command, no code, no limit.
  for (const old of ["Mac", "Terminal", "factkeep", "code", "tokens", "USD", "Profile"]) expect(one.note + one.action?.label).not.toContain(old);
});

/// Scenario: agents-as-pages: The press that starts it is the yes
test("the button that says yes starts it, and an agent with a yes is started without another yes", () => {
  const before = view({ line: fresh(), setup: setup({ approved: null }) });
  expect(before.action?.kind).toBe("start");
  const after = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup({ approved: 1 }) });
  expect(after.action).toEqual({ kind: "start-it", label: "Start it", isMain: true });
});

/// Scenario: agents-as-pages: A changed handbook asks again
test("a newer handbook makes the same button the new yes", () => {
  const one = view({ line: line({ approved: 1, waits: 2 }), setup: setup({ version: 2, approved: 1 }) });
  expect(one.action).toEqual({ kind: "start", label: "Start researcher — you agree to this handbook", isMain: true });
});

/// Scenario: agents-as-pages: A reader sees the facts and no button
test("a reader sees the state and the facts, and no button at all", () => {
  const before = view({ role: "read", line: fresh(), setup: setup({ approved: null }) });
  expect(before.state).toBe("Ready");
  expect(before.action).toBeNull();
  expect(before.other).toBeNull();
  expect(before.note).toContain("sent to DeepSeek");
  const running = view({ role: "read", line: line({ heard_at: "2026-02-06T09:00:00Z" }) });
  expect(running.state).toBe("Works by itself");
  expect(running.action).toBeNull();
});

/// Scenario: agents-as-pages: Only who may approve sees the start
test("only someone who may approve or manage sees a Start or Open button", () => {
  expect(view({ role: "approve", line: fresh(), setup: setup({ approved: null }) }).action?.kind).toBe("start");
  expect(view({ role: "manage", line: fresh(), setup: setup({ approved: null }) }).action?.kind).toBe("start");
  expect(view({ role: "work", line: fresh(), setup: setup({ approved: null }) }).action).toBeNull();
  expect(view({ role: "work", line: line(), setup: setup() }).action).toBeNull();
  // Someone who may write still gives work to an agent that is here.
  const here = line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code", heard_at: "2026-02-06T09:00:00Z" });
  expect(view({ role: "work", line: here, setup: setup({ agent: "agents/writer", builtin: false, runs: false }) }).other).toEqual({ kind: "work", label: "Give work", isMain: false });
});

/// Scenario: agents-as-pages: Admin has the same page
test("admin has the same template, with With Built-in and its description and round in the same frame", () => {
  const admin = fresh({ agent: "agents/admin", seat: { place: "writes", window: true, tools: {} }, job: "Helps the people of this space to begin, and keeps it in order." });
  const one = view({ line: admin, setup: setup({ agent: "agents/admin", approved: null, runs: false, builtin: true, handbook: "# admin" }) });
  expect(one.with).toBe("built-in");
  expect(one.action).toEqual({ kind: "start", label: "Start admin — you agree to this handbook", isMain: true });
  // A fresh space has the first pages of admin approved already, but not its kit: that first yes is still Start admin.
  const seeded = line({ agent: "agents/admin", approved: 1, waits: undefined, heard_at: undefined, seat: { place: "writes", window: true, tools: {} }, job: "Helps the people of this space to begin, and keeps it in order." });
  const firstYes = view({ line: seeded, setup: setup({ agent: "agents/admin", version: 1, approved: 1, runs: false, builtin: true, handbook: "# admin" }) });
  expect(firstYes.state).toBe("Ready");
  expect(firstYes.action).toEqual({ kind: "start", label: "Start admin — you agree to this handbook", isMain: true });
  // After that yes the kit runs: runs true, approved == version, and no second yes is asked.
  const after = view({ line: line({ agent: "agents/admin", approved: 2, waits: undefined, heard_at: undefined }), setup: setup({ agent: "agents/admin", version: 2, approved: 2, runs: true, builtin: true }) });
  expect(after.action).toEqual({ kind: "start-it", label: "Start it", isMain: true });
  expect(overviewNotes(admin)).toEqual({ job: "Helps the people of this space to begin, and keeps it in order.", round: "At once, then each morning at 06:00 UTC" });
  expect(overviewNotes(line({ job: "Finds answers." }))).toEqual({ job: "Finds answers." });
});

/// Scenario: agents-as-pages: The key is asked once
test("a built-in agent with no DeepSeek key says so and still offers Start; Not now changes nothing", () => {
  const one = view({ line: fresh(), setup: setup({ approved: null }), access: access({ key_ready: false }) });
  expect(one.needsKey).toBe(true);
  expect(one.state).toBe("Needs a DeepSeek key");
  expect(one.action).toEqual({ kind: "start", label: "Start researcher — you agree to this handbook", isMain: true });
  // With the key saved the same page says Ready and asks nothing.
  const ready = view({ line: fresh(), setup: setup({ approved: null }), access: access({ key_ready: true }) });
  expect(ready.needsKey).toBe(false);
  expect(ready.state).toBe("Ready");
  // Not now leaves the agent unapproved, so its page is the same page.
  expect(one.state).toBe("Needs a DeepSeek key");
});

/// Scenario: agents-as-pages: One click with the key saved
test("with the key saved the Start button asks for nothing and the page moves to Starting", () => {
  const one = view({ line: fresh(), setup: setup({ approved: null }), access: access({ key_ready: true }) });
  expect(one.needsKey).toBe(false);
  expect(one.action?.kind).toBe("start");
  expect(one.action?.isDisabled).toBeUndefined();
});

/// Scenario: agents-as-pages: Starting and then works by itself
test("Starting, Works by itself, and Start again with the plain sentence", () => {
  const queued = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup({ start: { state: "queued" } }) });
  expect(queued.state).toBe("Starting…");
  expect(queued.action).toEqual({ kind: "starting", label: "Starting…", isMain: true, isDisabled: true });
  const preparing = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup({ start: { state: "preparing" } }) });
  expect(preparing.state).toBe("Starting…");
  expect(preparing.action?.isDisabled).toBe(true);
  // A runner that was heard works by itself.
  const heard = line({ heard_at: "2026-02-06T09:00:00Z" });
  const works = view({ line: heard, setup: setup({ approved: 1 }) });
  expect(works.state).toBe("Works by itself");
  expect(works.action).toEqual({ kind: "works", label: "Works by itself", isMain: true, isDisabled: true });
  // A computer that is off is said as it is, and the page offers to start it again.
  const away = view({ line: heard, setup: setup(), stand: "Its computer is off", standIs: "away" });
  expect(away.state).toBe("Its computer is off");
  expect(away.action).toEqual({ kind: "start-again", label: "Start again", isMain: true });
  // A failure keeps its plain sentence and offers Start again.
  const failed = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup({ start: { state: "failed", says: "The Factkeep app did not take the request in time." } }) });
  expect(failed.state).toBe("Not started");
  expect(failed.action).toEqual({ kind: "start-again", label: "Start again", isMain: true });
  expect(failed.note).toBe("The Factkeep app did not take the request in time.");
  // A request that this page could not send says why too.
  const refused = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup(), failed: "Say yes to the handbook first." });
  expect(refused.action?.kind).toBe("start-again");
  expect(refused.note).toBe("Say yes to the handbook first.");
});

/// Scenario: agents-as-pages: A built-in agent that cannot run here
test("where no desktop app can start a built-in agent, the page says so plainly and offers Claude", () => {
  const before = view({ line: fresh(), setup: setup({ approved: null, desktop: false }) });
  expect(before.state).toBe("Cannot run here");
  expect(before.action).toEqual({ kind: "open-here", label: "Open Claude Code", isMain: true });
  expect(before.note).toContain("A built-in agent works by itself in the Factkeep app on a Mac.");
  expect(before.note).toContain("open Claude Code instead");
  const after = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup({ desktop: false }) });
  expect(after.state).toBe("Cannot run here");
  expect(after.action?.kind).toBe("open-here");
});

/// Scenario: agents-as-pages: A built-in agent on a Mac with no key saved
test("on a Mac with no key saved the page says Needs a DeepSeek key and Start opens the one dialog", () => {
  const one = view({ line: fresh({ approved: 1, waits: undefined }), setup: setup(), access: access({ key_ready: false }) });
  expect(one.state).toBe("Needs a DeepSeek key");
  expect(one.needsKey).toBe(true);
  expect(one.action).toEqual({ kind: "start-it", label: "Start it", isMain: true });
});

/// Scenario: agents-as-pages: Open Claude Code or Cowork
test("a window agent's first button opens its program, by With", () => {
  const window = (program: string | undefined, more: Partial<Line> = {}) =>
    line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program, ...more });
  const setupOf = (more: Partial<AgentSetup> = {}) => setup({ agent: "agents/writer", builtin: false, runs: false, ...more });
  const open = (program: string | undefined, more: Partial<Line> = {}) => view({ line: window(program, more), setup: setupOf() });
  expect(open("claude-code").action).toEqual({ kind: "open", label: "Open Claude Code", isMain: true });
  expect(open("cowork").action).toEqual({ kind: "open", label: "Open Cowork", isMain: true });
  expect(open("codex").action).toEqual({ kind: "open", label: "Open Codex", isMain: true });
  expect(open(undefined).action).toEqual({ kind: "open", label: "Open its program", isMain: true });
  const here = open("claude-code", { heard_at: "2026-02-06T09:00:00Z" });
  expect(here.state).toBe("Here");
  expect(here.action?.kind).toBe("open");
  expect(here.other).toEqual({ kind: "work", label: "Give work", isMain: false });
  expect(here.note).toContain("It works while its window is open.");
  expect(here.note).toContain("What it reads goes to Claude’s maker, not to DeepSeek.");
});

/// Scenario: agents-as-pages: Open with the yes first
test("a new window agent's button is the yes first, and then asks for the prompt", () => {
  const window = fresh({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code" });
  const one = view({ line: window, setup: setup({ agent: "agents/writer", approved: null, builtin: false, runs: false }) });
  expect(one.action).toEqual({ kind: "open-yes", label: "Open Claude Code — you agree to this handbook", isMain: true });
  expect(one.note).toContain("Opening Claude Code lets it read all pages of this space.");
  expect(one.note).toContain("What it reads goes to Claude’s maker, not to DeepSeek.");
});

/// Scenario: agents-as-pages: A Claude agent that cannot be opened
test("a failed open keeps its plain sentence on the page and still offers the prompt", () => {
  const window = line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code" });
  const one = view({ line: window, setup: setup({ agent: "agents/writer", builtin: false, runs: false, start: { state: "failed", says: "Claude Code is not installed on this Mac. Install it and try again." } }) });
  expect(one.note).toBe("Claude Code is not installed on this Mac. Install it and try again.");
  expect(one.state).toBe("Not opened");
  expect(one.action).toEqual({ kind: "open", label: "Open Claude Code", isMain: true });
});

/// Scenario: agents-as-pages: The one thing to do next
test("one main action follows the state, and every other action is quiet", () => {
  const window = line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code", heard_at: "2026-02-06T09:00:00Z" });
  const windowSetup = setup({ agent: "agents/writer", builtin: false, runs: false });
  const quietWindow = line({ agent: "agents/writer", seat: { place: "writes", window: true, tools: {} }, program: "claude-code", quiet: true, heard_at: "2026-02-06T09:00:00Z" });
  const cases = [
    view({ line: fresh(), setup: setup({ approved: null }) }),
    view({ line: fresh({ approved: 1, waits: undefined }), setup: setup() }),
    view({ line: window, setup: windowSetup }),
    view({ line: quietWindow, setup: windowSetup }),
    view({ line: line({ stands: "out" }), setup: setup() }),
  ];
  for (const one of cases) {
    expect(one.action?.isMain).toBe(true);
    if (one.other) expect(one.other.isMain).toBe(false);
  }
  expect(cases.map((one) => one.action?.kind)).toEqual(["start", "start-it", "open", "back", "in"]);
});
