import type { Me, TaskIs, TaskLine } from "../../client/shapes.ts";
import type { Tone } from "../../design/tile.tsx";
import { askedIn, isAgent, many, nameOf, wayName } from "../words.ts";

/** While a person still writes it, nobody else hears of it. */
export type Standing = TaskIs | "writing";

/** Where a task stands, as people say it. "To do", "In work", "Waits" and "Done" are the columns of the board. */
export const STANDS = {
  writing: { words: "Not handed over", tone: "grey" },
  to_do: { words: "To do", tone: "grey" },
  in_work: { words: "In work", tone: "blue" },
  waits: { words: "Waits for a yes", tone: "yellow" },
  done: { words: "Done", tone: "green" },
  dropped: { words: "Dropped", tone: "grey" },
} as const satisfies Record<Standing, { words: string; tone: Tone }>;
/** What stands above a column of the board. What waits has one, whether that is for a yes or for an answer. */
export const columnName = (column: TaskIs): string => (column === "waits" ? "Waits for you" : STANDS[column].words);
export const COLUMNS = ["to_do", "in_work", "waits", "done"] as const satisfies readonly TaskIs[];

/** The server says it in one word. One of before does not, and then it follows from the state. */
export function whereIs({ is, state, decide }: TaskLine): TaskIs {
  if (is) return is;
  if (state === "open") return "to_do";
  if (state === "done") return decide?.length ? "waits" : "done";
  return "claimed" in state ? "in_work" : "waiting" in state ? "waits" : "dropped";
}

/** What it waits for, if that is no yes. */
export const waitsWords = (line: TaskLine, asks: boolean): string | undefined => (line.thrown_away ? "Page in the trash" : asks && whereIs(line) === "waits" ? "Waits for an answer" : undefined);

/** The same in a word or two for its card, because a column does not say which it is. */
export function waitsFor(line: TaskLine): string | undefined {
  if (whereIs(line) !== "waits") return undefined;
  if (line.thrown_away) return "Page in the trash";
  return askedIn(line) === undefined ? "A yes" : many(line.asks ?? 1, "question");
}

/** The same for its label, which also says that nobody was asked yet. */
export const standsOf = (line: TaskLine): Standing => (line.writing && whereIs(line) === "to_do" ? "writing" : whereIs(line));

/** Who does it, or `null` as long as nobody does. If it waits or is over, that is whoever had it last. */
export function doerOf(line: TaskLine): string | null {
  const { state, for: who, held_by: last } = line;
  if (typeof state === "object" && "claimed" in state) return state.claimed.by;
  return (["waits", "done", "dropped"].includes(whereIs(line)) ? last : undefined) ?? who ?? null;
}
/** Whether it went on without anybody who took it, such as by hand. Then it is not true that nobody has it yet. */
export const isUnnamed = (line: TaskLine): boolean => doerOf(line) === null && ["waits", "done"].includes(whereIs(line));
export const doerName = (who: string | null, me: string): string => (who === null ? "Nobody yet" : who === me ? "You" : nameOf(who));

function grouped<One, Name>(all: readonly One[], of: (one: One) => Name): [Name, One[]][] {
  const groups = new Map<Name, One[]>();
  for (const one of all) groups.set(of(one), [...(groups.get(of(one)) ?? []), one]);
  return [...groups];
}

export type OfPerson = { who: string | null; name: string; lines: TaskLine[] };
/** The tasks of each person and agent. This person comes first, and what nobody does yet last. */
export function byPerson(lines: readonly TaskLine[], me: string): OfPerson[] {
  const rank = (who: string | null) => (who === me ? 0 : who === null ? 2 : 1);
  return grouped(lines, doerOf).map(([who, lines]) => ({ who, name: doerName(who, me), lines })).toSorted((one, other) => rank(one.who) - rank(other.who) || one.name.localeCompare(other.name, "en-GB"));
}

export type OfPage = { page: string | null; lines: TaskLine[] };
/** The tasks of each page, by its place. Those that stand on none come last. */
export const byPage = (lines: readonly TaskLine[]): OfPage[] =>
  grouped(lines, ({ page }) => page ?? null).map(([page, lines]) => ({ page, lines })).toSorted((one, other) => (one.page === null ? 1 : other.page === null ? -1 : one.page.localeCompare(other.page, "en-GB")));

/** Whether this person may move and change a task: it is theirs, they asked for it, or nobody does it. Whoever may say yes
 * may move any. The server decides, and this only keeps the app from offering what it would refuse. */
export const mayMove = (line: TaskLine, { name, role }: Pick<Me, "name" | "role">): boolean => role !== "read" && (role !== "work" || !line.for || line.for === name || line.asked_by === name);

/** Whether an agent works on it now. Then only that agent moves it. */
export const isHeld = ({ state }: TaskLine): boolean => typeof state === "object" && "claimed" in state && isAgent(state.claimed.by);

/** Where a person can move it by hand. A task waits for a yes when whoever does it asks for one, and never by hand. */
export function movesOf(line: TaskLine, me: Pick<Me, "name" | "role">): Standing[] {
  const now = whereIs(line);
  if (!mayMove(line, me)) return [];
  // What it gave waits for a yes, and only a yes or a no moves that.
  if (now === "waits" && line.state === "done") return [];
  // What stands on its page goes back to whoever writes it. Handing it over names a version, so only the page does that.
  const back = line.own_page && !line.writing && line.for !== me.name && now !== "done" && now !== "dropped" ? (["writing"] as const) : [];
  if (isHeld(line) || now === "waits") return [...back, "dropped"];
  return [...back, ...(["to_do", "in_work", "done", "dropped"] as const).filter((to) => to !== now && !(to === "in_work" && line.for && isAgent(line.for)))];
}

/** What stands below its title. `here` is the page whose list this is, which needs not say its own name. */
export function underOf({ page, asked_by, ...line }: TaskLine, me: string, called: (key: string) => string, here?: string): string {
  const isOwn = asked_by === me && (line.for === me || here !== undefined);
  const before = line.state === "open" ? (line.blocked_by?.length ?? 0) : 0;
  return [before ? `begins after ${many(before, "other task")}` : "", page && page !== here ? called(page) : "", line.scope && line.scope !== page ? `in ${wayName(line.scope)}` : "", !isOwn && asked_by !== line.for ? `asked by ${asked_by === me ? "you" : nameOf(asked_by)}` : ""].filter(Boolean).join(", ");
}

const [week, date] = [new Intl.DateTimeFormat("en-GB", { weekday: "short", timeZone: "UTC" }), new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", timeZone: "UTC" })];
/** "Thu 31 Dec". A day has no hour, so it is the same one everywhere. */
export function dayName(day: string): string {
  const at = Date.parse(`${day}T00:00:00Z`);
  return Number.isNaN(at) ? day : `${week.format(at)} ${date.format(at)}`;
}
