import type { Reviewed, Tip, TipLine } from "../../client/shapes.ts";
import { large, nameFrom, nameOf } from "../words.ts";

export type SkillFile = { path: string; id: string; name: string };

/** A runner takes the skills from the first of these places that has any. */
const PLACES = ["skills/", ".agents/skills/"];
const OWN_TEXT = "/SKILL.md";

/** The skills among the files of a folder. */
export function skillsIn(folder: Pick<Reviewed, "blocks"> | undefined): SkillFile[] {
  const files = (folder?.blocks ?? []).flatMap((block) => (block.shape === "table" ? block.rows.map(([path = ""]) => path) : []));
  const place = PLACES.find((one) => files.some((path) => path.startsWith(one)));
  if (place === undefined) return [];
  return files
    .filter((path) => path.startsWith(place) && path.endsWith(OWN_TEXT))
    .map((path) => ({ path, id: path.slice(place.length, -OWN_TEXT.length) }))
    .filter(({ id }) => id && !id.includes("/"))
    .map(({ path, id }) => ({ path, id, name: large(id.replace(/[-_]+/g, " ")) }));
}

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
