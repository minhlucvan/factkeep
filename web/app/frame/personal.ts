import type { Agents, Beginning, Members } from "../../client/shapes.ts";
import { AGENTS, BEGINNING, MEMBERS } from "../questions.ts";
import { useAnswer } from "../using.tsx";

/** The built-in admin comes with every space and is no member of a team by itself. */
const ADMIN = "agents/admin";

/**
 * Whether a space is still one person alone: no other member, no assistant besides the built-in admin, and no folder in
 * step. The built-in admin comes with every space and is no reason to show the team frame. A folder in step or any added
 * agent makes it a full space again.
 */
export function isPersonalSpace(members: Members | undefined, agents: Agents | undefined, folders: Beginning["folders"]): boolean {
  if (!members || !agents) return false;
  if (members.members.length > 1) return false;
  const others = agents.agents.filter((one) => one.agent !== ADMIN && one.stands !== "out" && (one.approved || one.waits));
  if (others.length > 0) return false;
  return !(folders ?? []).some((one) => one.approved && one.pages > 0);
}

/** The answer, or undefined while it is not known yet. The calm frame waits until it is sure. */
export function usePersonalSpace(): boolean | undefined {
  const members = useAnswer<Members>(MEMBERS);
  const agents = useAnswer<Agents>(AGENTS);
  const beginning = useAnswer<Beginning>(BEGINNING);
  if (!members.value || !agents.value || !beginning.value) return undefined;
  return isPersonalSpace(members.value, agents.value, beginning.value.folders);
}
