import { expect, test } from "vitest";

import { accessOf, setupOf, taskOf } from "../questions.ts";
import {
  addClaude,
  handOver,
  moveToClaude,
  prepareOnboarding,
  runBuiltIn,
  startClaude,
  type SpaceTalk,
} from "./build.ts";
import {
  CLAUDE_AGENT,
  DEFAULT_PROMPT,
  ONBOARDING_TITLE,
  onboardingText,
  sourcesKey,
} from "./space.ts";

const ADMIN = "agents/admin";
const PROVIDER_KEY = "sk-test-provider-secret-0123456789abcdef";

const file = (text: string, name: string, type = "text/markdown") => new File([text], name, { type });

type Call = { path: string; body: Record<string, unknown> };

/** A fake new space that records every call and answers the reads that the flow asks. */
const recording = (answers: Record<string, unknown> = {}) => {
  const events: string[] = [];
  const calls: Call[] = [];
  const kept: string[] = [];
  const made: string[] = [];
  const opened: string[] = [];
  const asked: string[] = [];
  const told: Record<string, unknown> = { ...answers };
  const talk: SpaceTalk = {
    act: (async (path: string, body: unknown) => {
      events.push(path);
      calls.push({ path, body: body as Record<string, unknown> });
      if (path === "/v1/do/job.begin") {
        return { task: "sys/tasks/t1", version: 2, page: { key: "set-up-this-space", version: 1 } };
      }
      if (path === "/v1/do/agent.prompt") {
        return {
          agent: CLAUDE_AGENT,
          program: "claude-code",
          prompt: "Join the space “Tea shop” as agents/claude. Take the task “Set up this space”.",
          desktop: false,
          opened: false,
        };
      }
      return {};
    }) as SpaceTalk["act"],
    keepFile: async (sha256) => {
      events.push("keep");
      kept.push(sha256);
      return {};
    },
    ask: async <Value>(question: string): Promise<Value> => {
      events.push(`ask ${question}`);
      asked.push(question);
      if (!(question in told)) throw new Error(`the test did not answer ${question}`);
      return told[question] as Value;
    },
  };
  const io = {
    makeSpace: async (name: string) => {
      events.push("space");
      made.push(name);
      return { address: "new-address", name, you: "people/ana", secret: "never-shown" };
    },
    open: (address: string): SpaceTalk => {
      opened.push(address);
      return talk;
    },
  };
  return { events, calls, kept, made, opened, asked, told, io, talk };
};

const picked = [
  { path: "Pricing.md", file: file("# Pricing\n\n2.10", "Pricing.md") },
  { path: "Suppliers/Suppliers.md", file: file("# Suppliers\n\nA farm.", "Suppliers.md") },
];

const builtInAnswers = () => ({
  [accessOf(ADMIN)]: { key_ready: true },
  [setupOf(ADMIN)]: { version: 1, desktop: true },
});

/// Scenario: create-a-space: Built-in creates the space first and hands the task at once
test("the space is made first, the files kept and the plan-first task created, then handed to admin, approved by the click and started", async () => {
  const { events, calls, kept, made, opened, io, talk } = recording(builtInAnswers());
  const prepared = await prepareOnboarding(io, { id: "b1", name: "  Tea shop  ", instruction: "Keep prices at the top.", picked });
  expect(made).toEqual(["Tea shop"]);
  expect(opened).toContain("new-address");
  expect(prepared).toMatchObject({ made: { address: "new-address", name: "Tea shop" }, page: "set-up-this-space", task: "sys/tasks/t1", taskVersion: 2, pageVersion: 1 });
  expect(events[0]).toBe("space");
  // The space comes first; every write after it is in the new space.
  expect(events.slice(0, 2)).toEqual(["space", "keep"]);
  expect(kept).toHaveLength(2);
  // The files are one folder artifact in a hidden build area of the new space.
  const push = calls.find((one) => one.path === "/v1/team/push");
  const artifact = (push?.body.artifacts as { key: string; artifact: { _artifact: { title: string; body: { folder: Record<string, { sha256: string; size: number }> } } } }[])?.[0];
  expect(artifact?.key).toBe(sourcesKey("b1"));
  expect(artifact?.key).toBe("space-builds/b1/sources");
  expect(Object.keys(artifact?.artifact._artifact.body.folder ?? {})).toEqual(["Pricing.md", "Suppliers/Suppliers.md"]);
  expect(artifact?.artifact._artifact.body.folder["Pricing.md"]?.size).toBe(15);
  // A real task page: plan first, the files as its inputs, the person's prompt in its words.
  const begun = calls.find((one) => one.path === "/v1/do/job.begin")?.body;
  expect(begun).toMatchObject({
    title: ONBOARDING_TITLE,
    writing: true,
    plan: true,
    inputs: ["space-builds/b1/sources"],
  });
  expect(begun?.text).toBe(
    onboardingText({
      name: "Tea shop",
      instruction: "Keep prices at the top.",
      files: [{ path: "Pricing.md", size: 15 }, { path: "Suppliers/Suppliers.md", size: 20 }],
    }),
  );
  // Preparing makes no hand-over yet.
  expect(calls.some((one) => ["/v1/do/task.change", "/v1/do/task.give"].includes(one.path))).toBe(false);

  await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: ADMIN });
  expect(calls.find((one) => one.path === "/v1/do/task.change")?.body).toEqual({ task: "sys/tasks/t1", saw: 2, for: "agents/admin" });
  expect(calls.find((one) => one.path === "/v1/do/task.give")?.body).toEqual({ task: "sys/tasks/t1", saw: 1, plan: true });

  // The click is admin's yes; a desktop app is here, so the runner start is asked for.
  const outcome = await runBuiltIn(talk);
  expect(outcome.kind).toBe("started");
  expect(calls.find((one) => one.path === "/v1/do/agent.begin")?.body).toEqual({ agent: "agents/admin", saw: 1 });
  expect(calls.find((one) => one.path === "/v1/do/agent.start")?.body).toEqual({ agent: "agents/admin" });

  // The space comes first, then the files, then the task, then the hand-over, then the yes, then the start.
  const at = (path: string) => events.indexOf(path);
  expect(at("/v1/do/job.begin")).toBeGreaterThan(-1);
  expect(events.lastIndexOf("keep")).toBeLessThan(at("/v1/team/push"));
  expect(at("/v1/team/push")).toBeLessThan(at("/v1/do/job.begin"));
  expect(at("/v1/do/job.begin")).toBeLessThan(at("/v1/do/task.change"));
  expect(at("/v1/do/task.change")).toBeLessThan(at("/v1/do/task.give"));
  expect(at("/v1/do/task.give")).toBeLessThan(at("/v1/do/agent.begin"));
  expect(at("/v1/do/agent.begin")).toBeLessThan(at("/v1/do/agent.start"));
  // The app never starts a plan or claims a task, and never approves the plan.
  expect(calls.some((one) => ["/v1/do/plan.start", "/v1/tasks/claim", "/v1/do/task.claim"].includes(one.path))).toBe(false);
});

/// Scenario: create-a-space: A built-in start asks for the DeepSeek key only when none is saved
test("a built-in start asks for the key only when none is saved, and Save and start continues the same click", async () => {
  const { calls, told, io, talk } = recording({ [accessOf(ADMIN)]: { key_ready: false }, [setupOf(ADMIN)]: { version: 1, desktop: true } });
  const prepared = await prepareOnboarding(io, { id: "b1", name: "Tea shop", instruction: "", picked: [] });
  await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: ADMIN });

  const first = await runBuiltIn(talk);
  expect(first.kind).toBe("needs-key");
  // Nothing is approved or started while no key is saved; the task stays handed and waiting.
  expect(calls.some((one) => ["/v1/do/agent.begin", "/v1/do/agent.start"].includes(one.path))).toBe(false);
  expect(calls.some((one) => one.path === "/v1/do/task.give")).toBe(true);

  // Save and start keeps the key in the Vault, then continues the same click: no dialog, begin and start.
  told[accessOf(ADMIN)] = { key_ready: true };
  const second = await runBuiltIn(talk);
  expect(second.kind).toBe("started");
  expect(calls.find((one) => one.path === "/v1/do/agent.begin")?.body).toEqual({ agent: "agents/admin", saw: 1 });
  expect(calls.find((one) => one.path === "/v1/do/agent.start")?.body).toEqual({ agent: "agents/admin" });
  // The key value never passes through this flow (the key dialog sends it to the Vault); nothing of it is in a payload.
  expect(calls.some((one) => one.path === "/v1/do/vault.add")).toBe(false);
  expect(JSON.stringify(calls)).not.toContain(PROVIDER_KEY);
});

/// Scenario: create-a-space: A built-in that cannot start here says so and offers Claude
test("a built-in with no desktop app is never started, and the same task can be moved to Claude", async () => {
  const { calls, told, io, talk } = recording({ [accessOf(ADMIN)]: { key_ready: true }, [setupOf(ADMIN)]: { version: 1, desktop: false } });
  const prepared = await prepareOnboarding(io, { id: "b1", name: "Tea shop", instruction: "", picked: [] });
  await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: ADMIN });
  const away = await runBuiltIn(talk);
  expect(away.kind).toBe("no-desktop");
  expect(away.setup.desktop).toBe(false);
  // It never says it started: nothing was approved and no start was asked for.
  expect(calls.some((one) => ["/v1/do/agent.begin", "/v1/do/agent.start"].includes(one.path))).toBe(false);

  // Offering Claude moves the same handed task to the fixed Claude window agent and asks for its prompt.
  told[setupOf(CLAUDE_AGENT)] = { version: 1 };
  told[taskOf(prepared.task)] = { line: { key: prepared.task, version: 3 } };
  const claude = await moveToClaude(talk, { task: prepared.task, program: "cowork" });
  expect(calls.find((one) => one.path === "/v1/do/task.change" && (one.body as { for?: string }).for === "agents/claude")?.body).toEqual({ task: "sys/tasks/t1", saw: 3, for: "agents/claude" });
  const agentPush = calls.find((one) => one.path === "/v1/team/push" && (one.body.artifacts as { key: string }[])[0]?.key === CLAUDE_AGENT);
  expect(agentPush).toBeDefined();
  expect(calls.find((one) => one.path === "/v1/do/collection.change")?.body).toEqual({ in: "agents/claude", what: { page: { program: "cowork" } } });
  expect(calls.find((one) => one.path === "/v1/do/agent.window")?.body).toEqual({ agent: "agents/claude", saw: 1 });
  expect(calls.find((one) => one.path === "/v1/do/agent.prompt")?.body).toEqual({ agent: "agents/claude" });
  expect(claude.agent).toBe("agents/claude");
  expect(claude.shown).toMatchObject({ program: "claude-code", desktop: false, opened: false });
  expect(claude.shown.text).toContain("Join the space “Tea shop” as agents/claude.");
  // It is still the same one task: no second hand-over was made.
  expect(calls.filter((one) => one.path === "/v1/do/task.give")).toHaveLength(1);
});

/// Scenario: create-a-space: Claude gets the prompt and its task waits in To do
test("Claude gets the fixed window agent, the handed plan-first task and the prompt; admin is not approved or started", async () => {
  const { calls, kept, told, io, talk } = recording();
  const prepared = await prepareOnboarding(io, { id: "b1", name: "Tea shop", instruction: "Keep prices at the top.", picked });
  await addClaude(talk, "claude-code");
  // A Short handbook with the display name Claude, and a window seat.
  // Two files for the space's folder and two for the Claude agent's folder.
  expect(kept).toHaveLength(4);
  const push = calls.find((one) => one.path === "/v1/team/push" && (one.body.artifacts as { key: string }[])[0]?.key === "agents/claude");
  const artifact = (push?.body.artifacts as { key: string; artifact: { _artifact: { title: string; body: { folder: Record<string, { sha256: string; size: number }> } } } }[])?.[0];
  expect(artifact?.artifact._artifact.title).toBe("Claude");
  expect(Object.keys(artifact?.artifact._artifact.body.folder ?? {})).toEqual(["AGENTS.md", "agent.toml"]);
  expect(calls.find((one) => one.path === "/v1/do/collection.change")?.body).toEqual({ in: "agents/claude", what: { page: { program: "claude-code" } } });

  await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: CLAUDE_AGENT });
  expect(calls.find((one) => one.path === "/v1/do/task.change")?.body).toEqual({ task: "sys/tasks/t1", saw: 2, for: "agents/claude" });
  expect(calls.find((one) => one.path === "/v1/do/task.give")?.body).toEqual({ task: "sys/tasks/t1", saw: 1, plan: true });

  told[setupOf(CLAUDE_AGENT)] = { version: 1 };
  const claude = await startClaude(talk);
  expect(claude.agent).toBe("agents/claude");
  expect(claude.shown).toEqual({
    text: "Join the space “Tea shop” as agents/claude. Take the task “Set up this space”.",
    program: "claude-code",
    desktop: false,
    opened: false,
  });
  expect(calls.find((one) => one.path === "/v1/do/agent.window")?.body).toEqual({ agent: "agents/claude", saw: 1 });
  expect(calls.find((one) => one.path === "/v1/do/agent.prompt")?.body).toEqual({ agent: "agents/claude" });
  // Nothing is handed to admin; admin is not approved or started for the Claude way.
  expect(calls.some((one) => (one.body as { for?: string }).for === "agents/admin")).toBe(false);
  expect(calls.some((one) => ["/v1/do/agent.begin", "/v1/do/agent.start"].includes(one.path))).toBe(false);
  // The task is handed at once with the prompt and files: it waits in To do until Claude claims it.
  expect(calls.some((one) => one.path === "/v1/do/task.give")).toBe(true);
});

/// Scenario: create-a-space: No key is shown to a person and none is in the prompt or task
test("no provider key or Factkeep secret passes through the create-space flow or the task page", async () => {
  const { calls, io, talk } = recording(builtInAnswers());
  const prepared = await prepareOnboarding(io, { id: "b1", name: "Tea shop", instruction: "Keep prices at the top.", picked });
  await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: ADMIN });
  await runBuiltIn(talk);
  // The task page holds the person's prompt and files, never a key.
  const text = String(calls.find((one) => one.path === "/v1/do/job.begin")?.body.text);
  expect(text).toContain("Keep prices at the top.");
  expect(text).toContain("Pricing.md");
  expect(text).not.toContain(PROVIDER_KEY);
  expect(text).not.toMatch(/\bsk-/);
  expect(text).not.toContain("fk_");
  // Nothing of this flow sends the provider key or a Vault action: only the key dialog writes to the Vault.
  expect(JSON.stringify(calls)).not.toContain(PROVIDER_KEY);
  expect(calls.some((one) => one.path === "/v1/do/vault.add")).toBe(false);
  // The prompt and task sent no user's prompt words to any other place than the task page they belong to.
  const pages = calls.filter((one) => one.path === "/v1/do/page.save");
  expect(pages).toHaveLength(0);
  // The default prompt is used when the field is empty.
  expect(DEFAULT_PROMPT).toContain("Ask me before inventing names, prices or facts.");
});
