import type { ChangedPage, Held, MandateChange } from "../../client/shapes.ts";
import { calledAs, dayWords, placeName, withUnit } from "../words.ts";

/** So many letters of a value stand in a line. All of it stands on the page. */
const LONGEST = 60;

const LINK = /^\[\[([^|\]]+)(?:\|([^\]]+))?\]\]$/;
/** One value as people read it. Nothing says here what kind it has. */
function word(value: string): string {
  if (value === "true") return "Yes";
  if (value === "false") return "No";
  if (/^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(value))) return dayWords(value);
  const [, page, called] = LINK.exec(value) ?? [];
  return called ?? (page ? placeName(page) : value);
}

function short(value: Held): string {
  const all = value === null ? "" : Array.isArray(value) ? value.map(word).join(", ") : typeof value === "string" ? word(value) : value.as_is;
  const letters = [...all.replace(/\s+/g, " ").trim()];
  return letters.length > LONGEST ? `${letters.slice(0, LONGEST).join("")}…` : letters.join("");
}

type Changed = ChangedPage["values"][number];
/** The name that the page has for it, what it was and what it is. */
const read = ({ name, called, unit, was, now }: Changed): [string, string, string] => [calledAs(name, called), withUnit(short(was), unit), withUnit(short(now), unit)];

/** What changed in a page, each in a line of its own, as Today has it: "Price 1.50, was 1.20". */
export function changedInLines({ values, more, text }: ChangedPage): string[] {
  const lines = values.map((value) => {
    const [name, was, now] = read(value);
    return `${name} ${now || "taken away"}${was && `, was ${was}`}`;
  });
  if (more > 0) lines.push(`And ${more.toLocaleString("en-GB")} more`);
  if (text) lines.push("Edited the text");
  return lines;
}

const plain = (value: unknown): string => (typeof value === "string" ? value : JSON.stringify(value));
/** What a mandate accepted or left, in one line for each thing. */
export function whatMoved({ moved, changed }: Pick<MandateChange, "moved" | "changed">): string[] {
  if (moved) return [moved.was === undefined ? plain(moved.now) : `${plain(moved.was)} to ${plain(moved.now)}`];
  return changed ? changedInLines(changed) : [];
}

/** What changed in a page, after the name of who did it: "changed Price to 1.50, it was 1.20". */
export function changedInWords({ values, more, text }: ChangedPage): string {
  const parts = values.map((value) => {
    const [name, was, now] = read(value);
    const before = was && `, it was ${was}`;
    if (!now) return `took ${name} away${before}`;
    return was ? `changed ${name} to ${now}${before}` : `set ${name} to ${now}`;
  });
  if (more > 0) parts.push(`and ${more.toLocaleString("en-GB")} more`);
  if (text) parts.push(`edited the text${parts.length ? " too" : ""}`);
  return parts.join("; ");
}
