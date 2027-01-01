/** What Create a space does with its AI: make the space first, keep the files in it, and prepare its plan-first task. */
import type { PromptShown } from "../agents/index.tsx";
import type { JobShown } from "../../client/jobs.ts";
import type { AgentAccessView, AgentPrompt, AgentSetup, SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Wire } from "../../client/wire.ts";
import { accessOf, setupOf, SPACES, taskOf } from "../questions.ts";
import {
  CLAUDE_AGENT,
  CLAUDE_NAME,
  ONBOARDING_AGENT,
  claudeFiles,
  forAgent,
  onboardingJob,
  onboardingText,
  planFirst,
  sha256Of,
  sourcesKey,
  type ClaudeProgram,
} from "./space.ts";

export type SpaceTalk = {
  /** One action in the new space. */
  act: <Value = unknown>(path: string, body: unknown) => Promise<Value>;
  /** Keeps a file by the SHA-256 of its bytes. */
  keepFile: (sha256: string, bytes: Blob, stop: AbortSignal) => Promise<unknown>;
  /** One read of the new space: its admin setup, its key, and the line of its task. */
  ask: <Value>(question: string) => Promise<Value>;
};

export type PickedBuild = { path: string; file: File };

export const makeSpace = (space: Pick<Space, "act">, name: string): Promise<SpaceMade> => space.act<SpaceMade>("/v1/spaces", { name: name.trim() }, [SPACES]);

/** The space that was just made, reached through its own address. The one-time key is never shown. */
export const openSpace = (address: string): SpaceTalk => {
  const wire = new Wire(`/s/${address}`);
  return {
    act: <Value = unknown>(path: string, body: unknown) => wire.act(path, body) as Promise<Value>,
    keepFile: (sha256, bytes, stop) => wire.keepFile(sha256, bytes, stop),
    ask: async <Value>(question: string): Promise<Value> => (await wire.ask(question)).value as Value,
  };
};

export type OnboardingAsk = {
  /** Makes the new space. */
  makeSpace: (name: string) => Promise<SpaceMade>;
  /** Opens that space for the writes that follow. */
  open: (address: string) => SpaceTalk;
  onProgress?: (done: number, total: number) => void;
  stop?: AbortSignal;
};

export type Onboarding = { id: string; name: string; instruction: string; picked: readonly PickedBuild[] };
export type Onboarded = { made: SpaceMade; page: string; task: string; taskVersion: number; pageVersion: number };

/**
 * Makes the space first, then keeps the files in a hidden folder of it and makes a real plan-first task of its own:
 * “Set up this space”, with the person's prompt (or the default) and the files as its inputs. The task is not yet for
 * anyone and not yet handed over.
 */
export async function prepareOnboarding(io: OnboardingAsk, { id, name, instruction, picked }: Onboarding): Promise<Onboarded> {
  const cleanName = name.trim();
  const made = await io.makeSpace(cleanName);
  const saver = io.open(made.address);
  const stop = io.stop ?? new AbortController().signal;
  const files: { path: string; size: number; sha256: string }[] = [];
  let done = 0;
  for (const one of picked) {
    const bytes = await one.file.arrayBuffer();
    const sha256 = await sha256Of(bytes);
    await saver.keepFile(sha256, new Blob([bytes]), stop);
    files.push({ path: one.path, size: bytes.byteLength, sha256 });
    done += 1;
    io.onProgress?.(done, picked.length);
  }
  const folder = Object.fromEntries(files.map((one) => [one.path, { sha256: one.sha256, size: one.size }]));
  await saver.act("/v1/team/push", {
    artifacts: [{ key: sourcesKey(id), artifact: { _artifact: { title: `Files for ${cleanName}`, body: { folder } } } }],
  });
  const text = onboardingText({ name: cleanName, instruction, files: files.map(({ path, size }) => ({ path, size })) });
  const job = (await saver.act("/v1/do/job.begin", onboardingJob(id, text))) as JobShown;
  const page = job.page?.key;
  const pageVersion = job.page?.version;
  if (!page || pageVersion === undefined) throw new Error("the onboarding task was made without a page of its own");
  return { made, page, task: job.task, taskVersion: job.version, pageVersion };
}

/**
 * Makes the onboarding task the work of the chosen AI and hands it over plan first at once. The app approves no plan
 * and builds nothing; admin or Claude writes a plan first and the person says yes on the normal plan page.
 */
export async function handOver(talk: SpaceTalk, { task, taskVersion, pageVersion, for: agent }: { task: string; taskVersion: number; pageVersion: number; for: string }): Promise<void> {
  await talk.act("/v1/do/task.change", forAgent(task, taskVersion, agent));
  await talk.act("/v1/do/task.give", planFirst(task, pageVersion));
}

export type BuiltInOutcome =
  | { kind: "started"; access: AgentAccessView; setup: AgentSetup }
  | { kind: "needs-key"; access: AgentAccessView; setup: AgentSetup }
  | { kind: "no-desktop"; access: AgentAccessView; setup: AgentSetup };

/** What the new space's admin says about its DeepSeek key, its handbook and whether a desktop app is here. */
export async function readBuiltIn(talk: SpaceTalk): Promise<{ access: AgentAccessView; setup: AgentSetup }> {
  const [access, setup] = await Promise.all([
    talk.ask<AgentAccessView>(accessOf(ONBOARDING_AGENT)),
    talk.ask<AgentSetup>(setupOf(ONBOARDING_AGENT)),
  ]);
  return { access, setup };
}

/**
 * The one click for a built-in start: asks first for the DeepSeek key only when none is saved, and for a desktop app
 * only when one is there. The click is admin's yes. Away from the desktop it starts nothing and says so.
 */
export async function runBuiltIn(talk: SpaceTalk): Promise<BuiltInOutcome> {
  const { access, setup } = await readBuiltIn(talk);
  if (access.key_ready === false) return { kind: "needs-key", access, setup };
  if (setup.desktop === false) return { kind: "no-desktop", access, setup };
  await talk.act("/v1/do/agent.begin", { agent: ONBOARDING_AGENT, saw: setup.version });
  await talk.act("/v1/do/agent.start", { agent: ONBOARDING_AGENT });
  return { kind: "started", access, setup };
}

/** Adds the fixed Claude window agent to the new space, with a short handbook, the display name Claude and the program
 * that the person chose. Nothing is approved yet. */
export async function addClaude(talk: SpaceTalk, program: ClaudeProgram): Promise<void> {
  const files = claudeFiles(program);
  const stop = new AbortController().signal;
  const folder: Record<string, { sha256: string; size: number }> = {};
  for (const { path, file } of files) {
    const bytes = await file.arrayBuffer();
    const sha256 = await sha256Of(bytes);
    await talk.keepFile(sha256, new Blob([bytes]), stop);
    folder[path] = { sha256, size: bytes.byteLength };
  }
  await talk.act("/v1/team/push", {
    artifacts: [{ key: CLAUDE_AGENT, artifact: { _artifact: { title: CLAUDE_NAME, body: { folder } } } }],
  });
  await talk.act("/v1/do/collection.change", { in: CLAUDE_AGENT, what: { page: { program } } });
}

export type ClaudeStart = { agent: string; asked: AgentPrompt; shown: PromptShown };

/** Asks the server for the Claude prompt of the new space's agent. It holds no key and no person's name. */
export async function askClaudePrompt(talk: SpaceTalk): Promise<ClaudeStart> {
  const asked = await talk.act<AgentPrompt>("/v1/do/agent.prompt", { agent: CLAUDE_AGENT });
  return {
    agent: CLAUDE_AGENT,
    asked,
    shown: { text: asked.prompt, program: asked.program, desktop: asked.desktop, opened: asked.opened },
  };
}

/** The click is the Claude agent's yes (\`agent.window\`), then the prompt is asked for (\`agent.prompt\`). */
export async function startClaude(talk: SpaceTalk): Promise<ClaudeStart> {
  const setup = await talk.ask<AgentSetup>(setupOf(CLAUDE_AGENT));
  await talk.act("/v1/do/agent.window", { agent: CLAUDE_AGENT, saw: setup.version });
  return askClaudePrompt(talk);
}

/** Moves a task that was handed to admin over to the Claude agent of the same space, and asks for its prompt. Used when
 * a built-in start cannot run here and the person chooses Claude instead. */
export async function moveToClaude(talk: SpaceTalk, { task, program }: { task: string; program: ClaudeProgram }): Promise<ClaudeStart> {
  await addClaude(talk, program);
  const story = await talk.ask<{ line: { version: number } }>(taskOf(task));
  await talk.act("/v1/do/task.change", { task, saw: story.line.version, for: CLAUDE_AGENT });
  return startClaude(talk);
}
