import type { AgentAsks, Alike, BriefShown, Comparison, Doubt, Few, Graph, GraphThing, HandInShown, JournalEntry, Mentioned, MyTasks, NeedsYes, PageAt, PastDay, Reviewed, TaskLine, Today, Undecided, WaitingOne, WaitsForMe } from "../../client/shapes.ts";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { calledAs, dayId, dayWords, mandateAddress, mandateName, many, plainTitle, sentence, withTitles, withUnit } from "../words.ts";
import { inSentences, isDraft, type Both, type DayRow } from "./rows.ts";
import { needed } from "../waits.ts";

/** One thing that waits for this person: a yes, also to files of a space that somebody handed in, an answer to an agent, a step of work that is theirs, words that name them, or
 * the pages that an agent would make. Of the last one nobody knows the time, and `at` is empty. */
export type OneThing = { id: string; at: string; tag?: "Look closely" } & ({ is: "yes"; one: Both } | { is: "alike"; one: Alike } | { is: "ask"; one: AgentAsks } | { is: "mine"; one: WaitsForMe } | { is: "talk"; one: Mentioned } | { is: "brief"; one: BriefShown } | { is: "handed"; one: HandInShown });

const byAge = (one: OneThing, other: OneThing) => Date.parse(other.at) - Date.parse(one.at);

/** The pages that a yes to this one is for. */
export const yesesOf = (thing: OneThing): readonly PageAt[] => (thing.is === "yes" ? [thing.one] : thing.is === "alike" ? thing.one.of : []);
/** How many it counts for. The server counts each page. */
export const countOf = (things: readonly OneThing[]): number => things.reduce((sum, thing) => sum + (thing.is === "alike" ? thing.one.of.length : 1), 0);

/** Puts small changes of one kind by one agent into one row, in the place of the newest of them. What the list does not
 * have (yet, or any more) is in no group, and one alone is none. The versions are in the name of the group, so a newer one
 * of any of them makes another group, and nobody says yes to what they did not see. */
export function together(rest: readonly OneThing[], groups: readonly Alike[]): OneThing[] {
  const waits = new Set(rest.flatMap((thing) => (thing.is === "yes" ? [`${thing.one.key}@${thing.one.version}`] : [])));
  const nameOf = ({ key, version }: PageAt) => `${key}@${version}`;
  const all = groups.map((group) => ({ ...group, of: group.of.filter((one) => waits.has(nameOf(one))) })).filter(({ of }) => of.length > 1);
  const inOne = new Set(all.flatMap(({ of }) => of.map(nameOf)));
  const newest = (of: Alike["of"]) => of.map(({ at }) => at).reduce((one, other) => (Date.parse(one) > Date.parse(other) ? one : other));
  return [...rest.filter((thing) => thing.is !== "yes" || !inOne.has(nameOf(thing.one))), ...all.map((one): OneThing => ({ id: `alike ${one.of.map(nameOf).join(" ")}`, at: newest(one.of), is: "alike", one }))];
}

/** All that waits, in the order in which one goes through it: first what is unusual, then what holds up an agent, and then
 * the rest, the last one first. What asks for no yes comes after that. All that is counted is here. */
export function allThatWaits(day: Today, decides: boolean, few: Few<Both | WaitsForMe> = needed(day, decides), groups: readonly Alike[] = [], handed: readonly HandInShown[] = []): OneThing[] {
  const odd = decides ? (day.stopped?.list ?? []).map((one): OneThing => ({ id: one.key, at: one.at, tag: "Look closely", is: "yes", one })) : [];
  const asks = (day.questions?.list ?? []).map((one): OneThing => ({ id: one.key, at: one.changed_at, is: "ask", one }));
  const rest = few.list.map((one): OneThing => ("run" in one ? { id: one.run, at: one.at, is: "mine", one } : { id: one.key, at: one.at, is: "yes", one }));
  const files = decides ? handed.map((one): OneThing => ({ id: one.key, at: one.at, is: "handed", one })) : [];
  const briefs = (day.briefs ?? []).map((one): OneThing => ({ id: one.brief, at: "", is: "brief", one }));
  const talks = (day.mentions ?? []).map((one): OneThing => ({ id: one.thread, at: one.at, is: "talk", one }));
  return [...[odd, asks, [...together(rest, groups), ...files]].flatMap((part) => part.toSorted(byAge)), ...briefs, ...talks.toSorted(byAge)];
}

/** The results to look at again, without those that wait for a yes anyway: a yes or a no there settles the doubt too. */
export const doubtsBeside = (doubted: readonly Doubt[], things: readonly OneThing[]): Doubt[] =>
  doubted.filter(({ key, version }) => !things.some((thing) => yesesOf(thing).some((one) => one.key === key && one.version === version)));

/** What an agent learned at its work is no value, and all of that is read on a page of its own. */
const isTip = (key: string): boolean => /(^|\/)tips\/[^/]+$/.test(key);

/** The values that nobody said yes or no to, without those that stand above for another reason. `changed` are those that had
 * a yes before. */
export function valuesBeside({ person }: Undecided, doubts: readonly Doubt[], things: readonly OneThing[], changed: readonly { key: string }[] = []): { list: { key: string; version: number }[]; total: number; tips: number } {
  const above = new Set([...[...doubts, ...changed].map(({ key }) => key), ...things.flatMap((thing) => yesesOf(thing).map(({ key }) => key))]);
  const all = person?.facts ?? [];
  const list = all.filter(({ key }) => !above.has(key) && !isTip(key));
  // The server gives only the oldest and counts all of them, also what agents learned.
  const tips = person?.tips_total ?? 0;
  const unlisted = Math.max(0, tips - all.filter(({ key }) => isTip(key)).length);
  const far = person ? changed.filter(({ key }) => !all.some((one) => one.key === key)).length : 0;
  return { list, total: Math.max(list.length, (person?.facts_total ?? 0) - (all.length - list.length) - unlisted - far), tips };
}

/** Whether a yes needs more than what changed: a handbook with its tools, a folder, a mandate, steps, a plan and the checks of a kind are read and decided on
 * a page of their own, where all that they allow stands. */
export const isElsewhere = ({ kind }: Pick<NeedsYes, "kind">): boolean => kind === "agent" || kind === "folder" || kind === "mandate" || kind === "steps" || kind === "check" || kind === "plan";

/** Whether more is different than the short changes say: too many of them, or something that only the source has, like where
 * a link leads. */
export const hidesMore = ({ changes = [], more }: Pick<WaitingOne, "changes" | "more">, { also, source, not_compared, left_out }: Partial<Pick<Comparison, "also" | "source" | "not_compared" | "left_out">>): boolean =>
  more > 0 || changes.length === 0 || Boolean(also?.length || source?.lines.length || not_compared || left_out?.length);

/** What the server found besides the text and a person sees elsewhere: the title is among the changes, and the sources and a mark
 * against it stand beside the yes. How a program came to know it tells a reader nothing. */
const SAID_ELSEWHERE = ["title", "sources", "evidence", "status", "known by"];
export const withoutSaid = <One extends Partial<Pick<Reviewed, "also">>>(review: One): One => (review.also ? { ...review, also: review.also.filter(({ name }) => !SAID_ELSEWHERE.includes(name)) } : review);

/** Whether nothing stood there before. That no version is approved does not say so. A draft is no page until a yes puts it
 * somewhere, and it never goes where one stands. */
const isNewPage = ({ key, version }: PageAt): boolean => version === 1 || isDraft(key);

/** What stands above all of a text, if there is no approved version to compare it with. */
export const allIsNew = (one: PageAt): string =>
  isNewPage(one) ? "All of it is new." : "This page was there before, but no earlier version of it is approved. So a yes is for all of it.";

/** What it came from and what its yes does not name yet. `review` says what it rests on, and that stands there with its version. */
export const fromElse = (from: readonly PageAt[], review: Pick<Reviewed, "sources"> | undefined): PageAt[] => {
  const rests = new Set(Object.values(review?.sources ?? {}).map(({ key }) => key));
  return from.filter(({ key }) => !rests.has(key));
};

/** What a yes covers, without the page of the work that it came from: that is no news, and it stands with a link where it says
 * from what the text came. If that page changed since, it stays, because the yes is also for that. */
export function besideWork(review: Reviewed, work: string | null | undefined): Reviewed {
  const all = Object.entries(review.sources);
  const rest = all.filter(([, { key }]) => key !== work || review.moved.includes(key));
  return rest.length === all.length ? review : { ...review, sources: Object.fromEntries(rest), sources_total: review.sources_total - (all.length - rest.length) };
}

/** A value with each link told by the name of its page, and not as the file has it. A yes covers where a link leads, so other
 * words of its own do not hide that. */
export const linksRead = (value: string | undefined): string | undefined => (value === undefined ? undefined : withTitles(value, {}));

/** Why somebody has to say yes before the page goes to the trash or comes back. `before` is the version that a person approved.
 * Without one, only a page that was handed over as work asks for that. */
export const trashAsked = ({ asks, before }: Pick<WaitingOne, "asks" | "before">): string =>
  asks === "back"
    ? "A person put this page into the trash. With a yes it comes back, and with a no it stays there."
    : `A person ${before === undefined ? "handed this page over as work" : "approved this page"}. With a yes it goes to the trash, and with a no it stays.`;

/** The value of a property as its page shows it, with its unit. */
export function valueRead(value: string | undefined, { type, unit }: { type?: string; unit?: string }): string | undefined {
  if (type === "check" && (value === "true" || value === "false")) return value === "true" ? "Yes" : "No";
  if (type === "date" && value !== undefined && /^\d{4}-\d{2}-\d{2}$/.test(value)) return dayWords(value);
  const read = linksRead(value);
  return read === undefined ? undefined : withUnit(read, unit);
}

/** The first thing that is not as it was approved, short enough for one line. Nothing if no version was. */
export function changeInShort({ before, changes = [], more }: Pick<WaitingOne, "before" | "changes" | "more">): string | undefined {
  const [first] = changes;
  if (before === undefined || !first) return undefined;
  const rest = changes.length - 1 + more;
  const name = first.property === undefined ? undefined : calledAs(first.property, first.called);
  const after = valueRead(first.after, first);
  // The unit stands once, after the last of the two.
  const was = valueRead(first.before, after === undefined ? first : { ...first, unit: undefined });
  const said = name === undefined ? "Other words" : was === undefined ? `${name}: ${after ?? ""}` : after === undefined ? `${name} goes away` : `${was} → ${after}`;
  const short = [...said].length > 60 ? `${name ?? "The text"} is another` : said;
  return rest ? `${short}, and ${rest} more` : short;
}

/** What stands below the name in its row. What changes comes a moment later, so it is only added: why this waits, and where
 * it goes, stays under the eyes of who reads it. */
export function inRow(says: string, known: WaitingOne | undefined): string {
  const change = known && !known.trashed ? changeInShort(known) : undefined;
  return change === undefined ? says : inSentences([says, change]);
}

/** What a person did with one of them. */
export type Choice = "yes" | "no" | "back" | "restored" | "said" | "closed" | "later";
export const DID: Record<Choice, string> = { yes: "You said yes", no: "You said no", back: "Went back with your note", restored: "You brought it back", said: "You answered", closed: "You resolved it", later: "You put it aside" };

/** What comes after this one: the next that is open, from here on and then from the top. */
export function nextOf(ids: readonly string[], at: string, chosen: ReadonlyMap<string, Choice>): string | undefined {
  const place = ids.indexOf(at);
  return [...ids.slice(place + 1), ...ids.slice(0, place)].find((id) => !chosen.has(id));
}

const words = (how: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat("en-GB", how);
const [short, long] = [words({ weekday: "short" }), words({ weekday: "long", day: "numeric", month: "long" })];
export type Day = { id: string; short: string; number: string; long: string };
/** Seven days, and the first of them is this one. Some browsers put a comma after the name of the day. */
export const daysFrom = (now: Date): Day[] =>
  Array.from({ length: 7 }, (_, more) => dayAt(now, more));
export const dayBefore = (now: Date): Day => dayAt(now, -1);
function dayAt(now: Date, more: number): Day {
  const at = new Date(now.getFullYear(), now.getMonth(), now.getDate() + more);
  return { id: dayId(at), short: short.format(at), number: String(at.getDate()), long: long.format(at).replace(",", "") };
}

/** The days to which something can be put aside. The server keeps days and no hours. */
export function laterDays(now: Date): { name: string; until: string }[] {
  const toMonday = (8 - now.getDay()) % 7 || 7;
  const days = [{ name: "Tomorrow", until: dayAt(now, 1).id }];
  return toMonday === 1 ? days : [...days, { name: "Next week", until: dayAt(now, toMonday).id }];
}

/** A day that is over, in the rows of Today. */
export function pastRows({ decided, finished, without, day }: Pick<PastDay, "decided" | "finished" | "without" | "day">): Record<"decided" | "finished" | "without", DayRow[]> {
  const row = ({ title, pages = [], task, at, judged }: JournalEntry, place: number): DayRow => {
    const [page] = pages;
    const to = page ? pageAddress(page.key) : task ? taskAddress(task) : undefined;
    const says = judged ? [judged === "refused" ? "You said no" : judged === "let_on" ? "You let it go on" : "You said yes"] : [];
    return { id: `${at} ${place}`, look: page ? lookOf(page.key, {}) : LOOKS.tasks, name: plainTitle(title), to, says, by: null, at, isTimeless: true };
  };
  return {
    decided: decided.map(row),
    finished: finished.map(row),
    without: without.map(({ mandate, title, accepted }) => ({ id: mandate, look: LOOKS.mandate, name: mandateName(mandate, title), to: mandateAddress(mandate), says: [`${many(accepted, "change")} done without asking you`], by: null, at: `${day}T12:00:00Z`, isTimeless: true })),
  };
}

/** Whether this person took the task for that day, which is theirs alone. */
export const isTakenFor = ({ days = [] }: Pick<MyTasks, "days">, task: string, day: string): boolean => days.some((one) => one.task === task && one.day === day);
/** The tasks of this person that end on a day, and those that they took for it. */
export const tasksOn = (mine: Pick<MyTasks, "this_week" | "later" | "days">, day: string): TaskLine[] =>
  [...mine.this_week, ...mine.later].filter(({ key, until }) => until === day || isTakenFor(mine, key, day));

/** What this person did today. The server names what is done for longer than that. */
export const doneToday = (done: readonly TaskLine[], now: Date): TaskLine[] => done.filter(({ changed_at }) => new Date(changed_at).toDateString() === now.toDateString());

export const greeting = (hour: number, name: string): string => `Good ${hour < 12 ? "morning" : hour < 18 ? "afternoon" : "evening"}, ${name}`;

/** The reason of whoever made it, and why it waits. What both of them say stands there once, and nothing if nobody gave one. */
export function reasonOnce(reason: string | undefined, why: string | undefined): string | undefined {
  if (!reason) return why && sentence(why);
  const bare = (text: string) => text.trim().replace(/[.!?]+$/, "").toLowerCase();
  if (!why || bare(reason).includes(bare(why))) return reason;
  if (bare(why).includes(bare(reason))) return why;
  return `${reason.trim()} ${why}`;
}

/** The pages that this person approved and that are out of date now. It asks nothing, and the graph says it. */
export function oldPages({ things, lines }: Pick<Graph, "things" | "lines">, me: string): GraphThing[] {
  const mine = new Set(lines.flatMap(({ kind, from, to }) => (kind === "approved" && things[to]?.key === me ? [from] : [])));
  return things.filter(({ kind, out_of_date: isOld }, at) => kind === "page" && isOld && mine.has(at));
}

/** What is said of the pages that a waiting version touches. The server names only those that rest on an older one, and they
 * went out of date when it was written: a yes changes nothing about that. */
export const oldAlready = (count: number): string =>
  count === 0 ? "" : count === 1 ? "It is out of date already, because it rests on an older version." : "They are out of date already, because they rest on an older version.";

/** What stands at the top of Today. It says "Nothing waits for you" only when that is known, and when nothing below it asks to
 * be read: a tip, a doubt and a value that changed after a yes have a line of their own, and that one is enough. */
export function topOf({ all, doubts, tips, changed = 0, isKnown }: { all: number; doubts: number; tips: number; changed?: number; isKnown: boolean }): "waits" | "calm" | "quiet" | "unknown" {
  if (all > 0) return "waits";
  if (doubts > 0 || tips > 0 || changed > 0) return "quiet";
  return isKnown ? "calm" : "unknown";
}
