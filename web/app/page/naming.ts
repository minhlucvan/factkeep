import type { Column, Kind } from "../../client/shapes.ts";
import { calledIn } from "../folder/index.tsx";
import type { KindOfProperty } from "../frame/index.tsx";

/** A new property with such a name could count as the look of the page. */
const OF_THE_LOOK = ["icon", "color", "cover"];

/** What the server calls the kinds that a person chooses from. */
export const KINDS: Record<KindOfProperty, Kind> = { text: "words", number: "number", select: "choice", date: "date", person: "who", page: "page", check: "check" };
const NAMES: Record<KindOfProperty, string> = { text: "Text", number: "Number", select: "Choice", date: "Date", person: "Person", page: "Page", check: "Checkbox" };

/** Why nobody can use this name, or nothing. Two that differ only in capitals cannot be told apart. */
export function whyNoName(name: string, taken: readonly Column[]): string | undefined {
  if (!name) return "Give it a name first.";
  const word = name.toLowerCase();
  if (OF_THE_LOOK.includes(word) || taken.some((one) => [one.name, calledIn(one)].some((other) => other.toLowerCase() === word))) return "This name is taken. Choose another one.";
  return undefined;
}
/** The name of its kind, and with a number if that is taken. */
export function freeName(kind: KindOfProperty, taken: readonly Column[]): string {
  const name = NAMES[kind];
  for (let turn = 1; ; turn++) {
    const next = turn === 1 ? name : `${name} ${turn}`;
    if (!whyNoName(next, taken)) return next;
  }
}
