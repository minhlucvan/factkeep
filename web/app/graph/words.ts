import type { Doc, Held, LeadsTo, NewValue, Reviewed } from "../../client/shapes.ts";
import { dayWords, isAgent, many, nameOf, sentence } from "../words.ts";
import { VIEWS, type Filters, type ViewName } from "./choosing.ts";
import { changedBelow, type LineKind, type State, type Thing } from "../drawing/index.ts";

export const KINDS: Record<Thing["kind"], string> = { page: "Page", value: "Measured value", task: "Task", agent: "Agent", person: "Person", mandate: "Mandate" };
export const LINES: Record<LineKind, string> = { rests: "Rests on", links: "Links to", made: "Made by", approved: "Approved by" };
export const BESIDE: Record<keyof Filters["kinds"], string> = { value: "Measured values", task: "Tasks", who: "People and agents" };

/** Who may not say yes reads that it waits, and not that it waits for them. */
export const stateWords = (state: State, decides: boolean): string => ({ approved: "Approved", nobody: "Nobody looked yet", waits: decides ? "Waits for you" : "Waits for a yes", apart: "Nobody approved this version", refused: "A person said no", old: "Out of date", none: "Needs no yes" })[state];

/** What a view is called. Here too it waits only for whoever may say yes. */
export const viewWords = (view: ViewName, decides: boolean): string => (view === "waits" ? stateWords(view, decides) : VIEWS[view]);

/** The second line of a card. */
export function belowName(one: Thing, decides: boolean): string {
  const { kind, value, waits_value: next, place, state } = one;
  if (kind !== "value") return [place?.name ?? KINDS[kind], state !== "none" && stateWords(state, decides)].filter(Boolean).join(" · ");
  const waits = state === "waits" && next !== undefined ? `${next} ${decides ? "waits for you" : "waits for a yes"}` : "";
  if (one.isApart && next !== undefined) return [value, `${next} is not approved`].filter(Boolean).join(", ");
  return [value, waits].filter(Boolean).join(", ") || stateWords(state, decides);
}

/** What stands above the list of what a new value reached. That happens as soon as it is written, and a yes changes nothing
 * about it, so it must not read as if the yes did it. */
export const older = (count: number): string => (count === 1 ? "This rests on the version before" : "These rest on the version before");

/** How much is drawn, and in the view of what waits, how much of that is in Today alone. */
export function sumWords(things: number, lines: number, isWhole: boolean, beside = 0): string {
  if (beside > 0) return things ? `${sumWords(things, lines, isWhole)}. ${beside.toLocaleString("en-GB")} more ${beside === 1 ? "waits" : "wait"} in Today` : `Nothing on the map waits. ${many(beside, "thing")} ${beside === 1 ? "waits" : "wait"} in Today`;
  const says = things ? `${many(things, "thing")}, ${many(lines, "line")}` : "Nothing here";
  return isWhole ? says : `${says}. What they are tied to in other places is too much to show`;
}

/** Why something is out of date: the words of another page that are newer now, or else what has a newer version. */
export function whyOld(one: Thing, values: readonly NewValue[] = []): string {
  const value = values.find(({ was, now }) => now !== null && now !== was);
  if (value) return `It rests on ${value.was} for ${value.title ?? value.name ?? value.key}. The newest is ${value.now}.`;
  const direct = one.out.filter(({ kind, isBehind }) => kind === "rests" && isBehind).map(({ to }) => to);
  if (direct.length) return `It rests on an older version of ${namesOf(direct)}.`;
  const below = changedBelow(one);
  return below.length ? `Something below it changed: ${namesOf(below)}.` : "Something below it changed.";
}
const namesOf = ([first, ...more]: readonly Thing[]): string => (more.length ? `${first!.title} and ${more.length} more` : first!.title);

/** Why a value waits: who changed it, and what the mandate said. */
export function whyWaits({ versions, ruling }: Pick<Reviewed, "ruling"> & { versions: unknown }): string | undefined {
  const written = (Array.isArray(versions) ? versions[0] : undefined) as { wrote?: [string, string][] } | undefined;
  const by = written?.wrote?.find(([what]) => what === "agent" || what === "person")?.[1];
  const says = [by && `${nameOf(by)} changed it.`, ruling?.stopped && sentence(ruling.stopped.why)].filter(Boolean);
  return says.length ? says.join(" ") : undefined;
}

type Links = Readonly<Record<string, LeadsTo>>;
/** A text with the words that a reader sees in the place of its links. The server gives them as they are written. */
const read = (text: string, links: Links): string =>
  text.replace(/\[\[([^[\]\n]+)\]\]/g, (link, inner: string) => {
    const at = inner.indexOf("|");
    const to = Object.hasOwn(links, link) ? links[link] : undefined;
    return at >= 0 ? inner.slice(at + 1) : to && "title" in to ? to.title : inner;
  });

const DAY = /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$/;
const isPerson = (words: string): boolean => /^people\/[^\s/]+$/.test(words);
/** What a property holds, as people say it: a page by its title and somebody by their name. */
export function heldWords(held: Held, links: Links = {}): string {
  if (held === null) return "";
  if (typeof held === "object" && !Array.isArray(held)) return held.as_is;
  return [held].flat().map((one) => (DAY.test(one) ? dayWords(one) : isPerson(one) || (isAgent(one) && !/\s/.test(one)) ? nameOf(one) : read(one, links))).join(", ");
}

const MOST = 700;
/** The first words of a page, one line for each part of it. */
export function firstWords(doc: Doc | undefined, links: Links = {}): string {
  const lines: string[] = [];
  const inner = (node: Doc): string => (node.text === undefined ? undefined : read(node.text, links)) ?? (node.content ?? []).map(inner).join("");
  const walk = (node: Doc) => {
    if (node.type === "table") lines.push((node.content ?? []).map((row) => (row.content ?? []).map(inner).join(" | ")).join("\n"));
    else if (/^(doc|blockquote|bulletList|orderedList|taskList|listItem|taskItem)$/.test(node.type)) node.content?.forEach(walk);
    else lines.push(inner(node));
  };
  if (doc) walk(doc);
  return lines.filter((line) => line.trim()).join("\n\n").slice(0, MOST);
}

/** The day in the name of a task, which is the day on which someone asked for it. */
export const dayIn = (key: string): string | undefined => /^sys\/tasks\/(\d{4}-\d{2}-\d{2})-/.exec(key)?.[1];
