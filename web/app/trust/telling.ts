import type { AcceptedWay, Commit, MandateCheck, MandateInWords, MandateLine, MandatePaused, MandateWord, Undone } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import { dayWords, large, many, nameOf, placeName } from "../words.ts";

/** What the checks of the program are called. One that is newer keeps the name that it has. */
const CHECKS: Record<string, string> = {
  "moves-at-most": "Changes only a little",
  "one-of": "One of these",
  "agrees-with": "Agrees with another place",
  "said-by": "Somebody said it",
  "new-only": "Only new",
};
export const checkName = (check: string): string => CHECKS[check] ?? check;

/** The sign of a check, by what it is called. The tick already means a mandate. */
export const signOf = (name: string | undefined): SignName => {
  const signs: Record<string, SignName> = { [CHECKS["moves-at-most"] as string]: "number", [CHECKS["one-of"] as string]: "list", [CHECKS["agrees-with"] as string]: "link", [CHECKS["said-by"] as string]: "person", [CHECKS["new-only"] as string]: "plus" };
  return name === undefined ? "doc" : (signs[name] ?? "ask");
};
/** What a check said, with the names of places in place of their addresses. */
export const whyInWords = (why: string): string => why.replace(/^it quotes `/, "quoted from `").replace(/`([a-z0-9-]+(?:\/[a-z0-9-]+)+)`/g, (_, key: string) => (/^(agents|people)\//.test(key) ? nameOf(key) : placeName(key)));

/** The words of a sentence without links. */
export const inWords = (words: readonly MandateWord[], called: Readonly<Record<string, string>> = {}): string =>
  words.map((word) => ("text" in word ? word.text : "day" in word ? dayWords(word.day) : (called[word.place] ?? nameOf(word.place)))).join("");

const DAY = 86_400_000;
const isSameDay = (one: number, other: number) => new Date(one).toDateString() === new Date(other).toDateString();

/** "today", "yesterday" or the day. */
export function dayFrom(at: number, now: number): string {
  if (isSameDay(at, now)) return "today";
  const before = new Date(now);
  before.setDate(before.getDate() - 1);
  if (isSameDay(at, before.getTime())) return "yesterday";
  return new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long", ...(new Date(at).getFullYear() !== new Date(now).getFullYear() && { year: "numeric" }) }).format(at);
}

/** "today, 09:12", or the day alone. */
export const timeFrom = (at: number, now: number): string => (isSameDay(at, now) ? `today, ${new Intl.DateTimeFormat("en-GB", { timeStyle: "short" }).format(at)}` : dayFrom(at, now));

/** Who paused it, and when. The program pauses one by itself after too many corrections. */
export function pausedBy({ by, at }: MandatePaused, me: string, now: number): string {
  const who = by === me ? "you" : by ? nameOf(by) : "itself, after corrections";
  return `by ${who}, ${dayFrom(Date.parse(at), now)}`;
}

/** Why the yes to it does not count any more, with who gave it. A yes helps only if somebody can tell who may approve. */
export const noGiver = ({ without_giver: why, given_by: by, waits }: MandateLine, me: string): string =>
  waits === undefined ? large(whyInWords(why ?? "")) : by === me ? "You gave it, and could not approve for a time since" : `${by ? nameOf(by) : "Someone"} gave it, and may no longer approve or could not for a time since`;

/** What one did, in the list of all. */
export const didSoFar = ({ accepted, stopped }: MandateLine): string => `${accepted.toLocaleString("en-GB")} accepted, ${stopped ? stopped.toLocaleString("en-GB") : "none"} left to you`;

export const untilWords = ({ says, over }: MandateLine): string => (over ? "It is over" : says ? `until ${dayWords(says.until)}` : "");

/** How it went, in one line. Few corrections mean little if nobody looked, so both numbers stand together. */
export function howItWent({ accepted, today, stopped, corrected, of_last: ofLast, sample, looked, says }: MandateLine & { sample: number; looked: number }): string {
  const count = (many: number) => many.toLocaleString("en-GB");
  const allowed = says?.corrections?.allowed ?? 2;
  return [
    `${count(accepted)} accepted${today ? `, ${count(today)} of them today` : ""}`,
    `${stopped ? count(stopped) : "None"} left to you`,
    ofLast ? `People corrected ${corrected ? count(corrected) : "none"} of the last ${count(ofLast)}. After ${allowed + 1} it pauses by itself` : "",
    sample ? `${count(sample)} picked for you to check if you like, ${looked ? count(looked) : "none"} checked` : "",
  ]
    .filter(Boolean)
    .map((one) => `${one}.`)
    .join(" ");
}

/** From when on something is taken back. `at` is the beginning of that day for whoever looks. */
export type Since = { id: string; name: string; at: string };

const beginning = (at: number): Date => {
  const day = new Date(at);
  day.setHours(0, 0, 0, 0);
  return day;
};
const idOf = (day: Date): string => `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
const since = (at: number, now: number, more = ""): Since => {
  const day = beginning(at);
  return { id: idOf(day), name: dayFrom(day.getTime(), now) + more, at: day.toISOString() };
};

/** The days to pick from: today, yesterday, a week ago, and its first day. */
export function daysToPick(givenAt: string | undefined, now: number): Since[] {
  const first = givenAt === undefined ? undefined : Date.parse(givenAt);
  const days = [now, now - DAY, now - 7 * DAY].filter((day) => first === undefined || beginning(day) > beginning(first)).map((day) => since(day, now));
  return first === undefined ? days : [...days, since(first, now, isSameDay(first, now) ? "" : ", its first day")];
}

/** What a yes would change beside the properties, which say it on their own lines: checks that go and come, and the words. */
export function besides(was: MandateInWords, next: MandateInWords): { gone: MandateCheck[]; come: MandateCheck[]; isOtherText: boolean } {
  const says = ({ name, says }: MandateCheck) => JSON.stringify([name, says]);
  const without = (all: readonly MandateCheck[], others: readonly MandateCheck[]) => {
    const left = others.map(says);
    return all.filter((one) => {
      const at = left.indexOf(says(one));
      if (at >= 0) left.splice(at, 1);
      return at < 0;
    });
  };
  return { gone: without(was.checks, next.checks), come: without(next.checks, was.checks), isOtherText: (was.about?.text ?? "") !== (next.about?.text ?? "") };
}

/** A day as it can be typed: a week ago, so the example never gets old. */
export const exampleDay = (now: number): string => since(now - 7 * DAY, now).id;

/** A day that somebody typed, such as `2026-06-02`. `undefined` if it is none, or still to come. */
export function dayTyped(words: string, now: number): Since | undefined {
  const parts = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(words.trim())?.slice(1).map(Number);
  if (!parts) return undefined;
  const [year = 0, month = 0, day = 0] = parts;
  const at = new Date(year, month - 1, day);
  if (at.getMonth() !== month - 1 || at.getDate() !== day || at.getTime() > now) return undefined;
  return since(at.getTime(), now);
}

/** What was taken back, or what stood in the way. */
export type Result = { is: "done"; back: number; later: number } | { is: "again" } | { is: "nothing" };
export function resultOf({ done, back, later = [] }: Undone): Result {
  if (done) return { is: "done", back: back.length, later: later.length };
  return back.length ? { is: "again" } : { is: "nothing" };
}

/** What the second press sends. `saw` is what stood on the screen, so that nothing else is taken back. */
export const undoAsk = (mandate: string, from: Since, saw?: Commit) => ({ mandate, since: from.at, ...(saw !== undefined && { yes: true, saw }) });

export const changesInWords = (count: number): string => many(count, "change");

/** Who gave the mandate, and when. */
export const givenBy = ({ given_by: by, given_at: at }: AcceptedWay, now: number): string => `${large(nameOf(by))} gave the mandate${at ? ` ${dayFrom(Date.parse(at), now) === "today" ? "" : "on "}${dayFrom(Date.parse(at), now)}` : ""}`.replace("on yesterday", "yesterday");
