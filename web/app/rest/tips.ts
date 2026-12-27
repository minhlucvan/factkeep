import type { Tip, TipLine } from "../../client/shapes.ts";
import type { Tone } from "../../design/tile.tsx";
import { isAgent, nameOf, sentence, wayName } from "../words.ts";

/** Who gets a tip with a task, in a few words, and what more there is to say about that. */
export function getsIt({ reach, why, by }: TipLine): { label: string; tone: Tone; more: string } {
  if (reach === "proven") return { label: "Every agent gets it", tone: "green", more: "" };
  if (reach === "retired") return { label: "Nobody gets it", tone: "grey", more: why ? sentence(why) : "" };
  return { label: "Only its writer gets it", tone: "yellow", more: `Until a person says yes, only ${by && isAgent(by) ? nameOf(by) : "its writer"} gets it.` };
}

const PARTS = [
  ["when", "When"],
  ["do", "Do"],
  ["why", "Why"],
  ["not_when", "Not when"],
  ["ends_if", "It ends if"],
] as const;

export type TipPart = { name: string; /** `null` was taken out. */ words: string | null; isOther: boolean };

/** What a tip says. Next to an older one, each part knows whether it says something else now. */
export function partsOf(tip: Tip, older?: Tip): TipPart[] {
  return PARTS.flatMap(([part, name]) => {
    const [now, was] = [tip[part], older?.[part]];
    return now || was ? [{ name, words: now ?? null, isOther: older !== undefined && now !== was }] : [];
  });
}

/** The places that have tips, to choose one of them. */
export function scopesOf(scopes: Readonly<Record<string, number>>, chosen: string): { id: string; name: string; says?: string }[] {
  const known = Object.entries(scopes);
  // One from the address may have none any more, and must still be shown as chosen.
  if (chosen && !Object.hasOwn(scopes, chosen)) known.unshift([chosen, 0]);
  return [{ id: "", name: "Everywhere" }, ...known.map(([scope, count]) => ({ id: scope, name: wayName(scope), says: count.toLocaleString("en-GB") }))];
}
