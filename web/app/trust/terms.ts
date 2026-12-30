import type { Column, Kind, MandateLine, MandateSays, PageAt } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import { dayWords, large, lastPart, nameOf, placeName } from "../words.ts";

/** What a mandate says, as far as a person changes it where it stands. */
type Covers = { scope?: string; from: string[] };
type Moves = { rule: "moves-at-most"; percent: number };
/** One property in one line. `held` is what one writes into the box, and `words` what stands there. */
export type Term = { id: string; name: string; sign: SignName; kind: Kind; held: string; words: string; /** Where one press leads. */ place?: string };
/** A part of what goes to `/v1/do/mandate.change`. */
export type TermChange = Partial<Pick<MandateSays, "until" | "per_day" | "sample" | "over_people" | "corrections">> & { covers?: Covers; check?: unknown[] };

const [PER_DAY, SAMPLE, CORRECTIONS] = [100, 5, { allowed: 2, of_last: 50 }];
const MOST_SAMPLE = 100;
const ALL_AGENTS = "agents";

const coversOf = ({ covers }: MandateSays): Covers => covers as Covers;
export const isMoves = (check: unknown): check is Moves => (check as Partial<Moves> | null)?.rule === "moves-at-most";
const whoWords = (name: string): string => (name === ALL_AGENTS ? "all agents" : nameOf(name));

/** The properties, the ones that say what may happen first. `called` has the names of places. */
export function termsOf(says: MandateSays, called: Readonly<Record<string, string>> = {}): Term[] {
  const { scope, from } = coversOf(says);
  const { allowed, of_last: ofLast } = says.corrections ?? CORRECTIONS;
  const [perDay, sample] = [says.per_day ?? PER_DAY, says.sample ?? SAMPLE];
  const checks = (says.check ?? []).flatMap((check, at): Term[] =>
    isMoves(check) ? [{ id: `check-${at}`, name: "Changes only a little", sign: "number", kind: "number", held: String(check.percent), words: `by at most ${check.percent} percent, up or down` }] : [],
  );
  return [
    { id: "where", name: "Where", sign: "folder", kind: "words", held: scope ?? "", words: scope ? (called[scope] ?? placeName(scope)) : "everything here", ...(scope && { place: scope }) },
    { id: "who", name: "Who", sign: "agent", kind: "words", held: from.map((one) => (one.startsWith("agents/") ? nameOf(one) : one)).join(", "), words: from.map(whoWords).join(", ") },
    { id: "until", name: "Until", sign: "calendar", kind: "date", held: says.until, words: dayWords(says.until) },
    { id: "per_day", name: "Changes a day", sign: "clock", kind: "number", held: String(perDay), words: `at most ${perDay.toLocaleString("en-GB")}` },
    ...checks,
    { id: "people", name: "Also what people wrote", sign: "person", kind: "check", held: String(says.over_people ?? false), words: says.over_people ? "Yes" : "No" },
    { id: "sample", name: "For you to check", sign: "find", kind: "number", held: String(sample), words: `${sample} of 100, if you like` },
    { id: "pauses", name: "Pauses by itself", sign: "lock", kind: "number", held: String(allowed + 1), words: `after ${allowed + 1} ${allowed ? "corrections" : "correction"} among the last ${ofLast}` },
  ];
}

/** What stood there before, if that was something else. Two places can have the same name, and then their addresses tell
 * them apart. */
export function wasIn(now: Term, was: Term | undefined): string | undefined {
  if (!was) return undefined;
  if (was.words !== now.words) return was.words;
  return was.place !== now.place ? `${was.words} (${was.place})` : undefined;
}

export const columnOf = ({ id, name, kind }: Term): Column => ({ id, name: id, called: name, kind });

function wholeNumber(typed: string, least: number, most: number): number {
  const number = Number(typed.trim());
  if (!typed.trim() || !Number.isInteger(number) || number < least || number > most) throw new Error(`Write a whole number, ${least} to ${most.toLocaleString("en-GB")}.`);
  return number;
}

/** What someone wrote into the box of a property. It throws what is wrong, and what to write in its place. The server
 * looks at all of it once more. */
export function readTerm(says: MandateSays, id: string, typed: string): TermChange {
  const covers = coversOf(says);
  switch (id) {
    case "where":
      return { covers: { ...(typed.trim() && { scope: typed.trim() }), from: covers.from } };
    case "who": {
      const names = typed.split(",").flatMap((one) => one.trim() || []);
      if (!names.length) throw new Error("Name at least one agent, or write “agents” for all.");
      return { covers: { ...covers, from: names.map((one) => (one === "all agents" ? ALL_AGENTS : one === ALL_AGENTS || one === "people" || one.includes("/") ? one : `agents/${one}`)) } };
    }
    case "until":
      if (!/^\d{4}-\d{2}-\d{2}$/.test(typed)) throw new Error("Pick its last day.");
      return { until: typed };
    case "per_day":
      return { per_day: wholeNumber(typed, 1, 10_000) };
    case "sample":
      return { sample: wholeNumber(typed, 0, MOST_SAMPLE) };
    case "people":
      return { over_people: typed === "true" };
    case "pauses": {
      const { of_last: ofLast } = says.corrections ?? CORRECTIONS;
      return { corrections: { allowed: wholeNumber(typed, 1, ofLast) - 1, of_last: ofLast } };
    }
    default: {
      const percent = Number(typed.trim().replace(/\s*%$/, ""));
      if (!typed.trim() || !Number.isFinite(percent) || percent < 0) throw new Error("Write a number of percent, such as 20.");
      const at = Number(id.replace("check-", ""));
      return { check: (says.check ?? []).map((check, place) => (place === at ? { ...(check as Moves), percent } : check)) };
    }
  }
}

/** The mandate with these changes. Those of `covers` and of `check` go into each other. */
export function changed(says: MandateSays, changes: Readonly<Record<string, TermChange>>): MandateSays {
  let now = says;
  for (const [id, change] of Object.entries(changes)) {
    const [was, next] = [coversOf(now), change.covers];
    if (id === "where" && next) now = { ...now, covers: { ...(next.scope !== undefined && { scope: next.scope }), from: was.from } };
    else if (id === "who" && next) now = { ...now, covers: { ...was, from: next.from } };
    else if (id.startsWith("check-") && change.check) {
      const at = Number(id.slice("check-".length));
      now = { ...now, check: (now.check ?? []).map((check, place) => (place === at ? change.check?.[at] : check)) };
    } else now = { ...now, ...change };
  }
  return now;
}

/** What differs from what stands there, for the server. */
export function changeOf(says: MandateSays, changes: Readonly<Record<string, TermChange>>): TermChange {
  const now = changed(says, changes);
  const names = ["covers", "until", "per_day", "corrections", "sample", "over_people", "check"] as const;
  return Object.fromEntries(names.filter((name) => name in now && JSON.stringify(now[name]) !== JSON.stringify(says[name])).map((name) => [name, now[name]]));
}

/** All in the order of a tree: an inner one below the one around it, and those of a plugin one after the other at the end. */
export function asTree(all: readonly MandateLine[]): { one: MandateLine; deep: number }[] {
  const keys = new Set(all.map(({ mandate }) => mandate));
  const deepOf = (key: string): number => {
    let deep = 0;
    for (let at = key.lastIndexOf("/"); at > 0; at = key.lastIndexOf("/", at - 1)) if (keys.has(key.slice(0, at))) deep++;
    return deep;
  };
  // The first of a tree says where all of it stands.
  const topOf = (key: string): string => {
    let top = key;
    for (let at = key.lastIndexOf("/"); at > 0; at = key.lastIndexOf("/", at - 1)) if (keys.has(key.slice(0, at))) top = key.slice(0, at);
    return top;
  };
  const known = new Map(all.map((one) => [one.mandate, one]));
  const placeOf = (key: string): string => known.get(topOf(key))?.plugin?.key ?? "";
  // A slash comes before all letters, or `a-b` would stand between `a` and `a/c`.
  const inOrder = (key: string): string => key.replaceAll("/", "\u0001");
  const compare = (one: string, other: string): number => (one < other ? -1 : one > other ? 1 : 0);
  return [...all]
    .sort((one, other) => compare(placeOf(one.mandate), placeOf(other.mandate)) || compare(inOrder(one.mandate), inOrder(other.mandate)))
    .map((one) => ({ one, deep: deepOf(one.mandate) }));
}

/** The place whose own mandate it is, if it is not one of the whole space. */
export const homeOf = (key: string): string | undefined => /^(.+?)\/mandates\//.exec(key)?.[1];

/** Who brought it, and where alone it works. */
export function originOf({ mandate, plugin, asked, written_by: by }: MandateLine, me: string): string {
  const home = homeOf(mandate);
  const from = plugin ? `from the plugin ${pluginName(plugin)}` : asked ? (asked.by === me ? "from your sentence" : `from a sentence of ${nameOf(asked.by)}`) : by ? `from ${by === me ? "you" : nameOf(by)}` : "";
  return [from, home === undefined ? "" : `only for ${placeName(home)}`].filter(Boolean).join(", ");
}

/** The same in parts: first those without a plugin, and then one part for each plugin. */
export function inGroups(all: readonly MandateLine[]): { plugin?: PageAt; list: ReturnType<typeof asTree> }[] {
  const groups: { plugin?: PageAt; list: ReturnType<typeof asTree> }[] = [];
  let plugin: PageAt | undefined;
  for (const line of asTree(all)) {
    // An inner one stays with the one around it, whoever brought it.
    if (line.deep === 0) plugin = line.one.plugin;
    const last = groups.at(-1);
    if (last && last.plugin?.key === plugin?.key) last.list.push(line);
    else groups.push({ ...(plugin && { plugin }), list: [line] });
  }
  return groups;
}

export const pluginName = ({ key }: PageAt): string => placeName(lastPart(key));

/** What one keeps all inside it from, in one line. */
export function limitsOf(says: MandateSays | undefined): string {
  if (!says) return "Nobody can read it, so it accepts nothing";
  const terms = termsOf(says);
  const checks = terms.filter(({ id }) => id.startsWith("check-")).map(({ words }) => words);
  const perDay = says.per_day ?? PER_DAY;
  return large([`at most ${perDay.toLocaleString("en-GB")} ${perDay === 1 ? "change" : "changes"} a day`, ...checks, `until ${dayWords(says.until)}`].join(", "));
}
