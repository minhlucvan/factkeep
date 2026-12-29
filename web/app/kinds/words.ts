import type { KindCheckShown, KindDoes, KindFrom, KindProperty, WorkedValue } from "../../client/shapes.ts";
import { KIND } from "../folder/index.tsx";
import { lastPart, many, nameOf, placeName } from "../words.ts";

/** What a value may be, in plain words. `called` says the name of a kind, if whoever asks may see it. */
export function allowed({ type, choices, min, max, to, needed }: KindProperty, called: (key: string) => string | undefined): string {
  const leadsTo = to ? called(to) : undefined;
  const words = choices?.filter(({ removed }) => !removed).map(({ word }) => word);
  const says = [leadsTo ? `leads to ${leadsTo}` : "", words?.join(", ") ?? "", limitWords(min, max)].filter(Boolean);
  return [...(says.length ? says : [KIND[type].name]), ...(needed ? ["needed"] : [])].join(" · ");
}

export function limitWords(min: number | null | undefined, max: number | null | undefined): string {
  if (min == null) return max == null ? "" : `up to ${max}`;
  return max == null ? `from ${min}` : `${min} to ${max}`;
}

const NUMBER = "(-?\\d+(?:\\.\\d+)?)";
const BOTH = new RegExp(`^${NUMBER}\\s*(?:to|-|–)\\s*${NUMBER}$`, "i");
const ONE = new RegExp(`^(from|up to)\\s+${NUMBER}$`, "i");
/** What a person wrote as limits. Nothing is no limit, and `undefined` is what nobody can read. */
export function limitsIn(words: string): { min?: number; max?: number } | undefined {
  const text = words.trim();
  if (!text) return {};
  const both = BOTH.exec(text);
  if (both) {
    const [min, max] = [Number(both[1]), Number(both[2])];
    return min <= max ? { min, max } : undefined;
  }
  const one = ONE.exec(text);
  if (!one) return undefined;
  return /^from/i.test(one[1]!) ? { min: Number(one[2]) } : { max: Number(one[2]) };
}

/** What stands below a sentence, and whether one can switch it. A switch that does nothing would be a lie. */
export function doesNow({ stands, rule_says, locked, on }: KindDoes): { says: string | undefined; hasSwitch: boolean } {
  if (stands === "note") return { says: "A note. Nothing happens by itself.", hasSwitch: false };
  if (stands === "asked") return { says: "An agent is asked to make a rule of it. Until then nothing happens by itself.", hasSwitch: false };
  if (stands === "waits") return { says: `Waits for a yes${rule_says ? `: ${rule_says}` : ""}`, hasSwitch: false };
  if (locked) return { says: undefined, hasSwitch: false };
  return { says: `${on ? "Works" : "Off"}${rule_says ? `: ${rule_says}` : ""}`, hasSwitch: true };
}

/** What an agent is asked to do with a sentence. It must name the words as they stand there, or nobody sees that it was asked. */
export const forARule = (kind: string, { id, words }: Pick<KindDoes, "id" | "words">): string =>
  `Make a rule of what this kind does: “${words}”. Give it with \`kind.change\` for ${kind}, as \`rule\` of the sentence \`${id}\`, and then answer here in one sentence what it will do. If no rule can say it, answer why. It counts only after a person says yes.`;

export function fromWords(from: KindFrom): string {
  if (from === "factkeep") return "Comes with Factkeep";
  if ("plugin" in from) return `From the plugin ${placeName(lastPart(from.plugin))}`;
  if ("set" in from) return `From the set ${from.set}`;
  return `Made by ${nameOf(from.made.agent ?? from.made.person ?? "someone")}`;
}

/** How many pages a kind has. Tasks and mandates are often no pages, so nothing found at a kind with Factkeep says nothing. */
export const pagesOf = (kind: { pages: number; from: KindFrom }): string => (!kind.pages && kind.from === "factkeep" ? "" : many(kind.pages, "page"));

/** What a kind is called in the app, also before anybody gave it a name. */
export const kindName = (name: string): string => name || "New kind";

/** What a person must know of an approved check that rests or was changed after its yes, in one line. */
export function changedCheck({ words, says, stands, meanwhile, rests }: KindCheckShown): string | undefined {
  if (rests) return `The check “${rests.words}” does nothing now, because ${rests.misses} is gone or was changed.`;
  if (stands !== "waits" || !meanwhile) return undefined;
  return `“${words}” was changed to ${says}, and waits for a yes. Until then the approved one holds: ${meanwhile.says}.`;
}

/** Where the values of a worked-out property come from. Nobody writes them. */
export const comesFrom = ({ says, unit }: Pick<KindProperty, "says" | "unit">): string | undefined => (says ? `Worked out: ${says}${unit ? ` · in ${unit}` : ""}` : undefined);

/** The pages without which a value was worked out, in one sentence for each property. */
export const leftOut = (all: WorkedValue["left_out"] = []): string =>
  all
    .map(({ name, empty = 0, unread = 0 }) => {
      const parts = [empty && `${many(empty, "page that has", "pages that have")} no ${name}`, unread && `${many(unread, "page")} where ${empty ? "it" : name} cannot be read`].filter(Boolean);
      return parts.length ? ` Without ${parts.join(", and ")}.` : "";
    })
    .join("");
