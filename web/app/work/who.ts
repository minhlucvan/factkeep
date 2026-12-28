import type { One } from "../people/index.tsx";
import { isAgent } from "../words.ts";

/** Who can be given a step, in the order of `all`, which has the people first. Not an agent that is still being set up, is on
 * trial or only sees the space. Only a person signs. */
export function whoCan(all: readonly One[], isYes: boolean): string[] {
  const can = ({ name, role, line }: One) =>
    isAgent(name)
      ? !isYes && role !== undefined && role !== "read" && (!line || (line.stands === "team" && line.approved !== undefined && line.seat.place === "writes"))
      : role !== undefined && role !== "read" && (!isYes || role !== "work");
  return all.filter(can).map(({ name }) => name);
}
