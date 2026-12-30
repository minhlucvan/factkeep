import type { Tip, TipLine } from "../../client/shapes.ts";
import { nameFrom, nameOf } from "../words.ts";

/** What an agent gets with its work besides the knowledge for everyone: what it learned, and what lies in its folder. */
export const knowledgeOf = (all: readonly TipLine[], agent: string): TipLine[] => all.filter(({ key, by, reach }) => reach !== "retired" && (by === agent || key.startsWith(`${agent}/tips/`)));

const ENDING = "abcdefghijklmnopqrstuvwxyz0123456789";
/** What a person writes in plain words becomes knowledge. The first line is its title, and the rest is what to do. */
export function tipFrom(agent: string, words: string, by: string): { key: string; tip: Tip } {
  const [first = "", ...rest] = words.trim().split("\n");
  const title = first.trim();
  // Two of the same name must not take the place of each other.
  const end = [...crypto.getRandomValues(new Uint8Array(4))].map((one) => ENDING[one % ENDING.length]).join("");
  const name = nameFrom(title).slice(0, 60).replace(/-+$/, "");
  return { key: `${agent}/tips/${name ? `${name}-` : ""}${end}`, tip: { title, when: "With every task", do: rest.join("\n").trim() || title, why: `${nameOf(by)} wrote it for this agent`, ends_if: "A person takes it back" } };
}
