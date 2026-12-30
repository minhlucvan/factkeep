import type { Agents, Role, TaskLine } from "../../client/shapes.ts";
import { TABS, type TabId } from "../harness/index.ts";
import { stageOf } from "../tasks/index.tsx";
import { askedIn } from "../words.ts";

type Line = Agents["agents"][number];
export type Next = "start" | "back" | "in" | "work" | "nothing";

/** The one thing to do next with an agent. One that a plugin runs is started and stopped by its own buttons. */
export function nextFor(line: Line, role: Role, isRun: boolean): Next {
  const decides = role === "approve" || role === "manage";
  if (line.stands === "out") return decides && line.approved !== undefined ? "in" : "nothing";
  if (line.approved === undefined) return "nothing";
  if (!isRun && line.seat.window && role !== "read") {
    if (line.heard_at === undefined) return "start";
    if (line.quiet) return "back";
  }
  return decides && line.seat.place === "writes" ? "work" : "nothing";
}

/** Whether it reads its messages in a window of its own. */
export const readsHere = ({ approved, seat }: Line): boolean => approved !== undefined && seat.window && !seat.runs;

/** One that nobody reads messages to has no tabs for them. */
export const tabsOf = (hasTalk: boolean): (typeof TABS)[number][] => TABS.filter(({ id }) => hasTalk || (id !== "inbox" && id !== "outbox"));
export const openTab = (wanted: TabId, hasTalk: boolean): TabId => (tabsOf(hasTalk).some(({ id }) => id === wanted) ? wanted : "overview");

type Listed = Pick<TaskLine, "key" | "title" | "state" | "thrown_away">;
/** What it asks a person, the one that waits longest first. */
export const asksOf = <One extends Listed & { changed_at: string }>(all: readonly One[]): { line: One; asks: string }[] =>
  all.flatMap((line) => { const asks = askedIn(line); return asks ? [{ line, asks }] : []; }).toSorted((one, two) => Date.parse(one.line.changed_at) - Date.parse(two.line.changed_at));

/** Its tasks as its page has them: those that are open, what it works on first, and those that are over. */
export function sorted<One extends TaskLine>(all: readonly One[]): { open: One[]; done: One[] } {
  const place = { claimed: 0, waiting: 1, ready: 2, blocked: 3, done: 4, dropped: 4 } as const;
  // A result that waits for a yes is not over.
  const at = (one: One) => (one.decide?.length ? place.waiting : place[stageOf(one)]);
  return { open: all.filter((one) => at(one) < 4).toSorted((one, two) => at(one) - at(two)), done: all.filter((one) => at(one) === 4) };
}
