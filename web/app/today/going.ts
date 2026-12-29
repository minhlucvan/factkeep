import type { AgentAsks, Few, MyTasks, NeedsYes, TaskLine, Today, WaitingOne, WaitsForMe } from "../../client/shapes.ts";
import { dayId } from "../words.ts";
import { type Both } from "./rows.ts";
import { needed } from "../waits.ts";

/** One thing that waits for this person: a yes, an answer to an agent, or a step of work that is theirs. */
export type OneThing = { id: string; at: string; tag?: "Look closely" | "Waits for your answer" } & ({ is: "yes"; one: Both } | { is: "ask"; one: AgentAsks } | { is: "mine"; one: WaitsForMe });

const byAge = (one: OneThing, other: OneThing) => Date.parse(other.at) - Date.parse(one.at);

/** All that waits, in the order in which one goes through it: first what is unusual, then what holds up an agent, and then
 * the rest, the last one first. */
export function allThatWaits(day: Today, decides: boolean, few: Few<Both | WaitsForMe> = needed(day, decides)): OneThing[] {
  const odd = decides ? (day.stopped?.list ?? []).map((one): OneThing => ({ id: one.key, at: one.at, tag: "Look closely", is: "yes", one })) : [];
  const asks = (day.questions?.list ?? []).map((one): OneThing => ({ id: one.key, at: one.changed_at, tag: "Waits for your answer", is: "ask", one }));
  const rest = few.list.map((one): OneThing => ("run" in one ? { id: one.run, at: one.at, is: "mine", one } : { id: one.key, at: one.at, is: "yes", one }));
  return [odd, asks, rest].flatMap((part) => part.toSorted(byAge));
}

/** Whether a yes needs more than what changed: a handbook with its tools, a folder, a mandate and steps are read and decided on
 * a page of their own, where all that they allow stands. */
export const isElsewhere = ({ kind }: Pick<NeedsYes, "kind">): boolean => kind === "agent" || kind === "folder" || kind === "mandate" || kind === "steps";

/** The first thing that a yes changes, short enough for one line. */
export function changeInShort({ before, changes = [], more }: Pick<WaitingOne, "before" | "changes" | "more">): string | undefined {
  const [first] = changes;
  if (before === undefined) return "a new page";
  if (!first) return undefined;
  const rest = changes.length - 1 + more;
  const said = first.property === undefined ? "other words" : first.before === undefined ? `${first.property}: ${first.after ?? ""}` : first.after === undefined ? `${first.property} goes away` : `${first.before} → ${first.after}`;
  const short = [...said].length > 60 ? `${first.property ?? "The text"} is another` : said;
  return rest ? `${short}, and ${rest} more` : short;
}

/** What a person did with one of them. */
export type Choice = "yes" | "no" | "back" | "said";
export const DID: Record<Choice, string> = { yes: "You said yes", no: "You said no", back: "Went back with your note", said: "You answered" };

/** What comes after this one: the next that is open, from here on and then from the top. */
export function nextOf(ids: readonly string[], at: string, chosen: ReadonlyMap<string, Choice>): string | undefined {
  const place = ids.indexOf(at);
  return [...ids.slice(place + 1), ...ids.slice(0, place)].find((id) => !chosen.has(id));
}

/** What a person reads stays there when a newer version comes, because a yes is for what was shown. The same version told
 * again may replace it. */
export function whatIsShown<One extends { version: number }>(before: One | undefined, now: One | undefined): { shown: One | undefined; isOlder: boolean } {
  if (!before || !now || before.version === now.version) return { shown: now ?? before, isOlder: false };
  return { shown: before, isOlder: true };
}

const words = (how: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat("en-GB", how);
const [short, long] = [words({ weekday: "short" }), words({ weekday: "long", day: "numeric", month: "long" })];
export type Day = { id: string; short: string; number: string; long: string };
/** Seven days, and the first of them is this one. Some browsers put a comma after the name of the day. */
export const daysFrom = (now: Date): Day[] =>
  Array.from({ length: 7 }, (_, more) => {
    const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() + more);
    return { id: dayId(at), short: short.format(at), number: String(at.getDate()), long: long.format(at).replace(",", "") };
  });

/** The tasks of this person that end on a day. */
export const tasksOn = ({ this_week, later }: Pick<MyTasks, "this_week" | "later">, day: string): TaskLine[] => [...this_week, ...later].filter(({ until }) => until === day);

/** What this person did today. The server names what is done for longer than that. */
export const doneToday = (done: readonly TaskLine[], now: Date): TaskLine[] => done.filter(({ changed_at }) => new Date(changed_at).toDateString() === now.toDateString());

export const greeting = (hour: number, name: string): string => `Good ${hour < 12 ? "morning" : hour < 18 ? "afternoon" : "evening"}, ${name}`;

/** The reason of whoever made it, and why it waits. What both of them say stands there once. */
export function reasonOnce(reason: string, why: string | undefined): string {
  const bare = (text: string) => text.trim().replace(/[.!?]+$/, "").toLowerCase();
  if (!why || bare(reason).includes(bare(why))) return reason;
  if (bare(why).includes(bare(reason))) return why;
  return `${reason.trim()} ${why}`;
}
