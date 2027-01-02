import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { AgentAccessView, Agents, AgentSetup } from "../../client/shapes.ts";
import { partsOf } from "../plain.tsx";
import { GoingContext, type Going } from "../using.tsx";
import { Beside } from "./yes.tsx";
import { oneClickOf } from "./one-click.ts";

type Line = Agents["agents"][number];

const setup = (more: Partial<AgentSetup> = {}): AgentSetup => ({
  agent: "agents/admin",
  version: 1,
  approved: 1,
  runs: true,
  builtin: true,
  handbook: "# admin",
  beside: [],
  computer: null,
  uses: null,
  desktop: true,
  start: null,
  ...more,
});
const adminLine = (more: Partial<Line> = {}): Line => ({
  agent: "agents/admin",
  approved: 1,
  seat: { place: "writes", window: false, runs: "plugins/dsh", tools: {} },
  stands: "team",
  quiet: false,
  ...more,
});
const freshAdmin = (): Line => {
  const { approved: _, ...rest } = adminLine({ waits: 1, seat: { place: "writes", window: true, tools: {} } });
  return rest as Line;
};
const access = (more: Partial<AgentAccessView> = {}): AgentAccessView => ({ agent: "agents/admin", name: "admin", may_manage: true, model: "default", key_ready: true, routes: [], grants: [], hosts: [], ...more });
const view = (more: Partial<Parameters<typeof oneClickOf>[0]> = {}) => oneClickOf({ line: freshAdmin(), setup: setup({ approved: null, builtin: true, runs: false }), access: access(), role: "approve", ...more });

const going = { link: (to: string) => ({ href: `/s/tea${to}`, onOpen: () => undefined }) } as unknown as Going;
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
function beside(agent: string, files: readonly string[], version: number | null): string {
  return renderToStaticMarkup(
    <GoingContext value={going}>
      <Beside agent={agent} beside={files} version={version} />
    </GoingContext>,
  );
}

/// Scenario: built-in-agents: The first setup
test("the first click starts the first built-in agent, asks only for a missing key, and says where the pages go", () => {
  const one = view();
  expect(one.action).toEqual({ kind: "start", label: "Start admin — you agree to this handbook", isMain: true });
  expect(one.note).toContain("Starting admin lets it read all pages of this space.");
  expect(one.note).toContain("What it reads is sent to DeepSeek and worked on there.");
  // No Mac, no terminal, no code, no download or daily-limit question, no profile.
  const all = `${one.state} ${one.note} ${one.action?.label ?? ""}`;
  for (const old of ["Mac", "Terminal", "factkeep", "Choose", "code that it shows", "tokens", "USD", "Profile", "download"]) expect(all).not.toContain(old);
  // Only a missing key adds a step: the same click with a saved key asks nothing.
  expect(view({ access: access({ key_ready: false }) }).needsKey).toBe(true);
  expect(view().needsKey).toBe(false);
  // A fresh space has admin's first pages approved already (approved = version = 1), but not its kit (runs false): the
  // first click is still Start admin, and after that yes runs is true and no second yes is asked.
  const seeded = adminLine({ approved: 1, waits: undefined, heard_at: undefined, seat: { place: "writes", window: true, tools: {} } });
  const first = view({ line: seeded, setup: setup({ version: 1, approved: 1, runs: false, builtin: true }) });
  expect(first.action).toEqual({ kind: "start", label: "Start admin — you agree to this handbook", isMain: true });
  const after = view({ line: adminLine({ approved: 2, waits: undefined, heard_at: undefined }), setup: setup({ version: 2, approved: 2, runs: true, builtin: true }) });
  expect(after.action).toEqual({ kind: "start-it", label: "Start it", isMain: true });
  // After the yes the start request is one fixed request: Starting… then Works by itself.
  expect(view({ line: adminLine(), setup: setup({ start: { state: "queued" } }) }).state).toBe("Starting…");
  expect(view({ line: adminLine({ heard_at: "2026-02-06T09:00:00Z" }), setup: setup() }).state).toBe("Works by itself");
});

/// Scenario: built-in-agents: A yes to more than the handbook
test("what did not come with Factkeep is named before the yes, with a way to read it", () => {
  // The page hands the files that the yes covers to the note before it.
  expect(view({ setup: setup({ approved: null, builtin: true, runs: false, beside: ["agent.toml", "skills/send/SKILL.md"] }) }).beside).toEqual(["agent.toml", "skills/send/SKILL.md"]);
  expect(view({ setup: setup({ approved: null, builtin: true, runs: false }) }).beside).toEqual([]);
  expect(words(beside("agents/admin", [], 1))).toContain("All else in its folder came with Factkeep or has a yes already.");
  const html = beside("agents/admin", ["agent.toml", "skills/send/SKILL.md"], 4);
  expect(words(html)).toContain("This yes also covers 2 files that did not come with Factkeep: agent.toml , skills/send/SKILL.md . Read them");
  expect(html).toContain('href="/s/tea/w/agents/admin?v=4"');
  expect(words(html)).not.toContain("All else in its folder");
  // Many of them stay one line. All of them are where the link leads.
  const many = words(beside("agents/admin", Array.from({ length: 9 }, (_, at) => `skills/${at}/SKILL.md`), 4));
  expect(many).toContain("covers 9 files");
  expect(many).toContain("skills/4/SKILL.md and 4 more");
});

test("a handbook that is no page yet can be read", () => {
  expect(partsOf("# admin\n\n## Role\n\nI look\nthrough it.\n\n- I ask **first**.\n- I use `find`.\n")).toEqual([
    { shape: "heading", lines: ["Role"] },
    { shape: "words", lines: ["I look", "through it."] },
    { shape: "list", lines: ["I ask first.", "I use find."] },
  ]);
});
