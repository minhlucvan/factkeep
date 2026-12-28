import type { Stage, Task, TaskLine, TaskStep, TaskStory } from "../../client/shapes.ts";
import type { Tone } from "../../design/tile.tsx";
import { whoDid } from "../journal/index.tsx";
import { CODE, many, nameOf, plainTitle, wayName, wholeTime } from "../words.ts";

const hours = new Intl.DateTimeFormat("en-GB", { timeStyle: "short" });
/** On the same day the hour is enough. */
export const until = (at: number, now: number): string => (new Date(at).toDateString() === new Date(now).toDateString() ? hours.format(at) : wholeTime(at));

export type Said = { words: string; tone: Tone };

/** How far a task can be, in the order in which one chooses it. */
export const STAGES = {
  ready: { words: "Ready", tone: "grey" },
  blocked: { words: "Comes later", tone: "grey" },
  claimed: { words: "In work", tone: "blue" },
  waiting: { words: "Waits for a person", tone: "yellow" },
  done: { words: "Done", tone: "green" },
  dropped: { words: "Dropped", tone: "grey" },
} as const satisfies Record<Stage, Said>;

export const isStage = (word: string | null): word is Stage => word !== null && Object.hasOwn(STAGES, word);

/** A line of a chain does not say how far it is. */
export function stageOf({ state, blocked_by = [] }: TaskLine): Stage {
  if (state === "done") return "done";
  if (state === "open") return blocked_by.length ? "blocked" : "ready";
  return "claimed" in state ? "claimed" : "waiting" in state ? "waiting" : "dropped";
}

/** Who works on it, or for whom it is. */
export const whoHas = (line: TaskLine): string => nameOf(holderOf(line)?.by ?? line.for ?? "anyone");

/** Whether a list that is narrowed to these has this task. A place has all that is below it. */
export function isWanted(line: TaskLine, asked: { for?: string | undefined; asked_by?: string | undefined; scope?: string | undefined }): boolean {
  const { for: agent, asked_by, scope } = asked;
  return (!agent || line.for === agent) && (!asked_by || line.asked_by === asked_by) && (!scope || `${line.scope ?? ""}/`.startsWith(`${scope}/`));
}

/** What stands on its label. Work that is done and that nobody said yes to is not over. */
export const labelOf = (line: TaskLine): Said => (line.state === "done" && line.decide?.length ? { words: "Needs a yes", tone: "yellow" } : STAGES[stageOf(line)]);

export const holderOf = ({ state }: Pick<TaskLine, "state">) => (typeof state === "object" && "claimed" in state ? state.claimed : undefined);
export const askedIn = ({ state }: Pick<TaskLine, "state">): string | undefined => (typeof state === "object" && "waiting" in state ? state.waiting : undefined);
export const droppedIn = ({ state }: Pick<TaskLine, "state">): string | undefined => (typeof state === "object" && "dropped" in state ? state.dropped : undefined);

/** What stands between two backticks is code. */
export const codeIn = (text: string): (string | { code: string })[] => text.split(CODE).map((part, at) => (at % 2 ? { code: part } : part)).filter((part) => part !== "");

export type TaskRow = { id: string; name: string; label: Said; says: string[]; asks: string; at: string };

/** One task in the list. */
export function rowOf(line: TaskLine, me: string): TaskRow {
  const holder = holderOf(line);
  const by = whoDid(line.asked_by, me);
  const before = stageOf(line) === "blocked" ? (line.blocked_by?.length ?? 0) : 0;
  return {
    id: line.key,
    name: line.title,
    label: labelOf(line),
    says: [
      holder ? `${nameOf(holder.by)} works on it` : `for ${line.for ? nameOf(line.for) : "anyone"}`,
      line.scope ? `in ${wayName(line.scope)}` : "",
      before ? `after ${many(before, "task")}` : "",
      `asked by ${by === "You" ? "you" : by}`,
    ].filter(Boolean),
    asks: askedIn(line) ?? "",
    at: line.changed_at,
  };
}

export type Happened = { id: number; who: string; did: string; words: string; at: string; window: string };

/** An answer is stored behind the words that were there before it, with the name of whoever gave it. */
function answerIn(note: string, by = ""): string {
  const mark = `${by} answered: `;
  const at = note.lastIndexOf(mark);
  return at < 0 ? note : note.slice(at + mark.length);
}

/** Each version of a task, the oldest first, as one tells it. */
export function happened(steps: readonly TaskStep[], me: string): Happened[] {
  return steps.map(({ version, at, by, state, note = "" }, place) => {
    const before = steps[place - 1];
    const name = by.agent ?? by.person;
    // The words of a task go on from version to version, and here each stands with whoever wrote them.
    const own = note === before?.note ? "" : note;
    const goes = (words: string) => ({ did: words, words: own });
    const said = (): { did: string; words: string } => {
      if (state === "done") return goes(before?.state === "done" && !by.agent ? "said yes" : "finished it");
      if (state !== "open") {
        if ("claimed" in state) return goes(before && holderOf(before)?.instance === state.claimed.instance && holderOf(before)?.by === state.claimed.by ? "goes on with it" : "took it");
        return "waiting" in state ? { did: "asked", words: state.waiting } : { did: "dropped it", words: state.dropped };
      }
      if (!before) return goes("started it");
      if (askedIn(before) !== undefined) return { did: "answered", words: answerIn(own, by.person) };
      return goes(holderOf(before) && by.agent ? "gave it back" : "opened it again");
    };
    return { id: version, who: whoDid(name, me), ...said(), at, window: by.agent ? (by.session ?? "") : "" };
  });
}

/** Where a yes puts this draft. For one of a step the place is only a wish of its agent. */
export function whereTo({ place, stays, chosen }: NonNullable<Task["drafts"]>[number], isStopped = false): string {
  if (isStopped) return "It stays with this work, which was stopped";
  if (chosen) return chosen.place ? `It goes to ${wayName(chosen.place)}` : "It stays with this work";
  return stays ? "The steps or a person decide where it goes" : `It goes to ${wayName(place)}`;
}

export type Box = { id: string; name: string; who: string; state: "done" | "now" | "later" };

/** The steps of a task that stands alone: the work, and the yes if it needs one. */
export function boxesOf({ line, task }: Pick<TaskStory, "line" | "task">): Box[] {
  const { stage } = line;
  const isOver = stage === "dropped";
  const who = holderOf(line)?.by ?? line.for;
  const work: Box = { id: "work", name: plainTitle(line.title), who: who ? nameOf(who) : "Anyone", state: stage === "done" ? "done" : isOver ? "later" : "now" };
  if (!task.needs_yes) return [work];
  return [work, { id: "yes", name: "Reads it and says yes", who: nameOf(line.asked_by), state: stage !== "done" ? "later" : line.decide?.length ? "now" : "done" }];
}

/** What stands on the page below the title, without the title. */
export function textOf({ title, goal }: Pick<Task, "title" | "goal">): string {
  const lines = goal.split("\n");
  const first = lines.findIndex((line) => line.trim());
  const isTitle = lines[first]?.replace(/^[\s#>*-]+/, "").trim() === title;
  return (isTitle ? lines.slice(first + 1).join("\n") : goal).trim();
}

/** What Today did not name, because too many pages wait there. */
export const behind = (yes: { list: readonly unknown[]; total: number; complete: boolean } | undefined): string | undefined =>
  !yes || yes.complete ? undefined : `${many(yes.total, "page")} wait for a yes. Tasks of the oldest ${yes.list.length} stand first here, and Today has them all.`;

export const countOf = (total: number): string => (total ? many(total, "task") : "No tasks");
