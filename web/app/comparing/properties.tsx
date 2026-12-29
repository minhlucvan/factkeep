import type { Comparison, Held } from "../../client/shapes.ts";
import { said } from "../folder/index.tsx";
import { calledAs, withUnit } from "../words.ts";

type Kind = Parameters<typeof said>[1];
const KINDS: readonly string[] = ["number", "date", "check", "choice", "many", "page", "status", "date_time", "who"] satisfies Kind[];
type Called = Readonly<Record<string, string>>;

/** A value as its page shows it. `titles` are those of the pages that it leads to. */
export function valueWords(value: Held | undefined, type: string | undefined, titles: Called = {}): string {
  if (Array.isArray(value)) return value.map((one) => valueWords(one, type, titles)).join(", ");
  const isLink = typeof value === "string" && /^\[\[[^[\]]+\]\]$/.test(value);
  return said(value, isLink ? "page" : type !== undefined && KINDS.includes(type) ? (type as Kind) : "words", titles);
}

/** What one property was and what it is now. */
export type Change = { name?: string; was: string; now: string };
export const changesOf = ({ properties = [], titles }: Comparison): Change[] => properties.map(({ name, called, type, unit, was, now }) => ({ name: calledAs(name, called), was: withUnit(valueWords(was, type, titles), unit), now: withUnit(valueWords(now, type, titles), unit) }));

/** Whether its properties are all that changed. If not, there is something to read. */
export const isToldByProperties = ({ properties, blocks, not_compared, left_out, also, source, too_large }: Comparison): boolean =>
  !!properties?.length && !blocks?.some(({ change }) => change) && !not_compared && !left_out?.length && !also?.length && !source?.lines.length && !too_large;

/** A change as one reads it in a line: `Grams left 310 → 140`. An empty property that came or went has only its name. */
export const FromTo = ({ one: { name, was, now } }: { one: Change }) => (
  <>
    {name && <><bdi>{name}</bdi> </>}
    {(was || now) && (
      <span className="from-to">
        <bdi>{was || "nothing"}</bdi> <span aria-hidden="true">→</span>
        <span className="unseen">to</span> <b><bdi>{now || "nothing"}</bdi></b>
      </span>
    )}
  </>
);
