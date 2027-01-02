import type { AgentAccessView, AgentSetup, Agents, Role } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.ts";
import type { Tone } from "../../design/tile.tsx";
import { nameOf } from "../words.ts";

type Line = Agents["agents"][number];
/** What a person reads of how an agent runs. */
export type OneLine = Pick<Line, "agent" | "approved" | "waits" | "seat" | "program" | "stands" | "heard_at" | "quiet" | "job">;

/** The four words of With, with the mark of each and the words of its one click. */
export type WithId = "built-in" | "claude-code" | "cowork" | "codex" | "another";
export const WITH: Record<WithId, { name: string; sign: SignName; tone: Tone; open: string; maker: string }> = {
  "built-in": { name: "Built-in", sign: "waves", tone: "blue", open: "Start it", maker: "DeepSeek" },
  "claude-code": { name: "Claude Code", sign: "prompt", tone: "orange", open: "Open Claude Code", maker: "Claude’s maker" },
  cowork: { name: "Claude Cowork", sign: "prompt", tone: "orange", open: "Open Cowork", maker: "Claude’s maker" },
  codex: { name: "Codex", sign: "brackets", tone: "grey", open: "Open Codex", maker: "Codex’s maker" },
  another: { name: "Another", sign: "window", tone: "grey", open: "Open its program", maker: "that program’s maker" },
};

/** Which program runs an agent, in the words of With. `builtin` comes from GET /v1/agent/setup, which knows admin
 * before its yes. Without it the seat of the agent says it. */
export function withOf(line: Pick<OneLine, "seat" | "program">, builtin?: boolean): WithId {
  if (builtin === true) return "built-in";
  if (line.seat.runs !== undefined) return line.seat.runs === "plugins/dsh" ? "built-in" : "another";
  switch (line.program) {
    case "claude-code":
    case "cowork":
    case "codex":
      return line.program;
    default:
      return "another";
  }
}

/** The With of a program as POST /v1/do/agent.prompt names it. */
export function withOfProgram(program: string | undefined): WithId {
  return program === "claude-code" || program === "cowork" || program === "codex" ? program : "another";
}

/** The With of an agent in a list, where the list can know it. A fresh admin has its first pages approved already and no
 * harness in its folder: only GET /v1/agent/setup tells that it will be Built-in, so the list leaves it out. */
export function withOfList(line: Pick<OneLine, "agent" | "seat" | "program">): WithId | undefined {
  if (line.agent === "agents/admin" && line.seat.runs === undefined && line.program === undefined) return undefined;
  return withOf(line);
}

/** Whether a person still has to say yes to the handbook or to the kit. A fresh admin has its first pages approved
 * already, but not its kit: it runs Built-in only after that yes (setup.builtin true, setup.runs false). A changed
 * handbook asks again too. */
export function needsYesOf(line: Pick<OneLine, "approved" | "waits" | "seat" | "program">, setup: AgentSetup | undefined): boolean {
  const isBuiltin = withOf(line, setup?.builtin) === "built-in";
  return line.approved === undefined || line.waits !== undefined || (isBuiltin && setup?.runs === false);
}

/** What stands on the Overview in its own frame, besides what works: its description, and the round of admin. */
export function overviewNotes(line: Pick<OneLine, "agent" | "job">): { job?: string; round?: string } {
  return {
    ...(line.job ? { job: line.job } : {}),
    ...(line.agent === "agents/admin" ? { round: "At once, then each morning at 06:00 UTC" } : {}),
  };
}

export type ActionKind = "start" | "start-it" | "starting" | "start-again" | "works" | "open" | "open-yes" | "open-here" | "in" | "back" | "work";
export type Action = { kind: ActionKind; label: string; isMain: boolean; isDisabled?: boolean };
export type OneClick = {
  with: WithId;
  state: string;
  /** The one primary action, and what it says. `null` when this person may not take it. */
  action: Action | null;
  /** A second, quiet action, such as giving work. */
  other: Action | null;
  /** The sentence beside the button: what it reads, where it goes, or why it did not work. */
  note: string;
  /** Files besides the handbook that the yes covers, until it has a yes. */
  beside: string[];
  /** No DeepSeek key is saved for its model: the one key dialog opens before a built-in agent starts. */
  needsKey: boolean;
};

export type Ask = {
  line: OneLine;
  /** GET /v1/agent/setup. It says what the agent will run before its yes, whether a desktop app is here, and how the last
   * start stands. Without it no yes and no start is offered. */
  setup: AgentSetup | undefined;
  /** GET /v1/agent/access: its model and whether its key is saved. */
  access: AgentAccessView | undefined;
  role: Role;
  /** The words of the stand of a runner, when it was heard. */
  stand?: string;
  /** How that stand is, so that a computer that is off is not taken for one that works by itself. */
  standIs?: string;
  /** A request that this page could not send, in a plain sentence. */
  failed?: string;
  /** Whether this page is asking the server for a start right now. */
  isAsking?: boolean;
};

/** The one sentence of a built-in agent that no desktop app of this server can start. */
export const NO_DESKTOP = "A built-in agent works by itself in the Factkeep app on a Mac. Open Factkeep on the Mac that runs this space, or open Claude Code instead.";

/** All that the page of an agent needs to decide: its With, its one state line, its one primary action and the sentence
 * beside it. One template for admin, a preset, a custom agent and every window program. */
export function oneClickOf({ line, setup, access, role, stand, standIs, failed, isAsking = false }: Ask): OneClick {
  const decides = role === "approve" || role === "manage";
  const name = nameOf(line.agent);
  const withId = withOf(line, setup?.builtin);
  const isBuiltin = withId === "built-in";
  const needsYes = needsYesOf(line, setup);
  const keyMissing = access?.key_ready === false;
  const start = setup?.start;
  const says = failed ?? (start?.state === "failed" ? (start.says ?? "It did not start. Press Start again.") : undefined);
  const starting = isAsking || start?.state === "queued" || start?.state === "preparing";
  const heard = line.heard_at !== undefined;
  const desktop = setup?.desktop !== false;
  const ready = setup !== undefined && setup.version !== null;
  const meta = WITH[withId];
  const yesBuiltin = `Start ${name} — you agree to this handbook`;
  const yesWindow = `${meta.open} — you agree to this handbook`;
  const builtinNote = needsYes
    ? `Starting ${name} lets it read all pages of this space. What it reads is sent to DeepSeek and worked on there.`
    : "What it reads is sent to DeepSeek and worked on there.";
  const opening = meta.open.replace(/^Open /, "");
  const windowNote = needsYes
    ? `Opening ${opening} lets it read all pages of this space. What it reads goes to ${meta.maker}, not to DeepSeek.`
    : `It works while its window is open. What it reads goes to ${meta.maker}, not to DeepSeek.`;

  let state: string;
  if (line.stands === "out") state = "Let go";
  else if (needsYes) state = isBuiltin && !desktop ? "Cannot run here" : isBuiltin && keyMissing ? "Needs a DeepSeek key" : "Ready";
  else if (isBuiltin) {
    if (starting) state = "Starting…";
    else if (says) state = "Not started";
    else if (heard) state = stand && !["Ready", "At work", "Works by itself"].includes(stand) ? stand : "Works by itself";
    else if (!desktop) state = "Cannot run here";
    else if (keyMissing) state = "Needs a DeepSeek key";
    else state = "Ready to start";
  } else if (says) state = "Not opened";
  else if (!heard) state = "Ready";
  else state = line.quiet ? "Away" : "Here";

  let action: Action | null = null;
  let other: Action | null = null;
  let note = "";
  if (line.stands === "out") {
    if (decides && line.approved !== undefined) action = { kind: "in", label: "Take it back", isMain: true };
  } else if (needsYes) {
    if (isBuiltin) {
      note = desktop ? builtinNote : NO_DESKTOP;
      if (ready && decides) action = desktop ? { kind: "start", label: yesBuiltin, isMain: true } : { kind: "open-here", label: "Open Claude Code", isMain: true };
    } else {
      note = windowNote;
      if (ready && decides) action = { kind: "open-yes", label: yesWindow, isMain: true };
    }
  } else if (isBuiltin) {
    if (starting) {
      action = { kind: "starting", label: "Starting…", isMain: true, isDisabled: true };
      note = "Factkeep is getting the built-in runner ready. This can take a moment the first time. You can close the tab; it keeps running.";
    } else if (says) {
      action = decides ? { kind: "start-again", label: "Start again", isMain: true } : null;
      note = says;
    } else if (heard && standIs !== "away") {
      action = decides ? { kind: "works", label: "Works by itself", isMain: true, isDisabled: true } : null;
      note = builtinNote;
      if (line.seat.place === "writes" && role !== "read") other = { kind: "work", label: "Give work", isMain: false };
    } else if (!desktop) {
      action = decides ? { kind: "open-here", label: "Open Claude Code", isMain: true } : null;
      note = NO_DESKTOP;
    } else {
      // A computer that is off can be started again; one that was never heard is started for the first time.
      action = decides ? { kind: heard ? "start-again" : "start-it", label: heard ? "Start again" : "Start it", isMain: true } : null;
      note = builtinNote;
      if (heard && line.seat.place === "writes" && role !== "read") other = { kind: "work", label: "Give work", isMain: false };
    }
  } else if (says) {
    // An open that failed keeps its sentence, and the prompt with Copy prompt stays one press away.
    note = says;
    if (decides) action = { kind: "open", label: meta.open, isMain: true };
    if (!line.quiet && line.seat.place === "writes" && role !== "read") other = { kind: "work", label: "Give work", isMain: false };
  } else if (line.quiet) {
    note = windowNote;
    if (role !== "read") action = { kind: "back", label: "Bring it back", isMain: true };
    if (decides) other = { kind: "open", label: meta.open, isMain: false };
  } else {
    note = windowNote;
    if (decides) action = { kind: "open", label: meta.open, isMain: true };
    if (line.seat.place === "writes" && role !== "read") other = { kind: "work", label: "Give work", isMain: false };
  }
  return { with: withId, state, action, other, note, beside: needsYes ? (setup?.beside ?? []) : [], needsKey: isBuiltin && keyMissing };
}
