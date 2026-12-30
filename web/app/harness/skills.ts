import type { Agents, Reviewed } from "../../client/shapes.ts";
import { reviewOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { large } from "../words.ts";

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

type Line = Agents["agents"][number];
/** What counts of its folder, or what waits if nothing counts yet. */
export const versionOf = ({ approved, waits }: Pick<Line, "approved" | "waits">): number | undefined => approved ?? waits;

/** The folder of an agent, with its files and the decision about it. */
export function useFolder(line: Line | undefined): { value: Reviewed | undefined; why: unknown } {
  const version = line && versionOf(line);
  return useAnswer<Reviewed>(line && version !== undefined ? reviewOf(line.agent, version) : null);
}
