import type { Doc, Held, NewValue, Reviewed } from "../../client/shapes.ts";
import { many, nameOf, sentence } from "../words.ts";
import type { Filters } from "./choosing.ts";
import type { LineKind, State, Thing } from "./things.ts";

export const KINDS: Record<Thing["kind"], string> = { page: "Page", value: "Measured value", task: "Task", agent: "Agent", person: "Person", mandate: "Mandate" };
export const LINES: Record<LineKind, string> = { rests: "Rests on", links: "Links to", made: "Made by", approved: "Approved by" };
export const BESIDE: Record<keyof Filters["kinds"], string> = { value: "Measured values", task: "Tasks", who: "People and agents" };

/** Who may not say yes reads that it waits, and not that it waits for them. */
export const stateWords = (state: State, decides: boolean): string => ({ approved: "Approved", nobody: "Nobody looked yet", waits: decides ? "Waits for you" : "Waits for a yes", refused: "A person said no", old: "Out of date", none: "Needs no yes" })[state];

/** The second line of a card. */
export function belowName(one: Thing, decides: boolean): string {
  const { kind, value, waits_value: next, place, state } = one;
  if (kind !== "value") return [place?.name ?? KINDS[kind], state !== "none" && stateWords(state, decides)].filter(Boolean).join(" · ");
  const waits = state === "waits" && next !== undefined ? `${next} ${decides ? "waits for you" : "waits for a yes"}` : "";
  return [value, waits].filter(Boolean).join(", ") || stateWords(state, decides);
}

/** What stands above the list of what a new value reached. That happens as soon as it is written, and a yes changes nothing
 * about it, so it must not read as if the yes did it. */
export const reached = (count: number): string => (count === 1 ? "This is out of date" : `These ${count} are out of date`);

/** How much is drawn. */
export function sumWords(things: number, lines: number, isWhole: boolean): string {
  const says = things ? `${many(things, "thing")}, ${many(lines, "line")}` : "Nothing here";
  return isWhole ? says : `${says}. What they are tied to in other places is too much to show`;
}

/** Why something is out of date: the words of another page that are newer now, or else what has a newer version. */
export function whyOld(values: readonly NewValue[] = [], moved: readonly string[] = []): string {
  const value = values.find(({ was, now }) => now !== null && now !== was);
  if (value) return `It still rests on ${value.was} for ${value.title ?? value.name ?? value.key}. That is ${value.now} now.`;
  const [first, ...more] = moved;
  if (first === undefined) return "Something further below it is out of date.";
  return more.length ? `${first} and ${more.length} more have a newer version than the one it rests on.` : `${first} has a newer version than the one it rests on.`;
}

/** Why a value waits: who changed it, and what the mandate said. */
export function whyWaits({ versions, ruling }: Pick<Reviewed, "ruling"> & { versions: unknown }): string | undefined {
  const written = (Array.isArray(versions) ? versions[0] : undefined) as { wrote?: [string, string][] } | undefined;
  const by = written?.wrote?.find(([what]) => what === "agent" || what === "person")?.[1];
  const says = [by && `${nameOf(by)} changed it.`, ruling?.stopped && sentence(ruling.stopped.why)].filter(Boolean);
  return says.length ? says.join(" ") : undefined;
}

export const heldWords = (held: Held): string => (held === null ? "" : typeof held === "string" ? held : Array.isArray(held) ? held.join(", ") : held.as_is);

const MOST = 700;
/** The first words of a page, one line for each part of it. */
export function firstWords(doc: Doc | undefined): string {
  const lines: string[] = [];
  const inner = (node: Doc): string => node.text ?? (node.content ?? []).map(inner).join("");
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
