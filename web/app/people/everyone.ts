import type { Agents, AtWork, Members, Role } from "../../client/shapes.ts";
import { AGENTS, AT_WORK, MEMBERS } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { isAgent, MAY } from "../words.ts";

export const ADMIN = "agents/admin";

export type One = {
  name: string;
  /** Missing for an agent that has a handbook and no login yet. */
  role?: Role;
  line?: Agents["agents"][number];
  works?: AtWork["agents"][number];
};

/** The agents of the space. One with a handbook belongs to it before it has a login: someone must read that, and then start it.
 * One without a login whose handbook got a no is still in the list of the server, and does not belong to it. */
export function agentsHere(agents: Agents, members: Members): Agents["agents"] {
  const known = new Set(members.members.map(({ name }) => name));
  return agents.agents.filter(({ agent, approved, waits }) => known.has(agent) || approved || waits);
}

/** Who belongs to the space, the people first. */
export function useEveryone(): { all: One[] | undefined; hasAdmin: boolean; why: unknown } {
  const members = useAnswer<Members>(MEMBERS);
  const agents = useAnswer<Agents>(AGENTS);
  const atWork = useAnswer<AtWork>(AT_WORK);
  const why = members.why ?? agents.why ?? atWork.why;
  if (!members.value || !agents.value || !atWork.value) return { all: undefined, hasAdmin: false, why };
  const lines = new Map(agents.value.agents.map((line) => [line.agent, line]));
  const works = new Map(atWork.value.agents.map((one) => [one.key, one]));
  const known = new Set(members.value.members.map(({ name }) => name));
  const coming = agentsHere(agents.value, members.value).filter(({ agent }) => !known.has(agent)).map(({ agent }) => ({ name: agent }));
  const all = [...members.value.members, ...coming].map((one): One => {
    const [line, work] = [lines.get(one.name), works.get(one.name)];
    return { ...one, ...(line && { line }), ...(work && { works: work }) };
  });
  all.sort((one, two) => Number(isAgent(one.name)) - Number(isAgent(two.name)) || (one.name < two.name ? -1 : 1));
  return { all, hasAdmin: lines.get(ADMIN)?.quiet === false, why };
}

/** What someone may do. For an agent its handbook says so, and a person approved that. A key can only take from it. */
export const may = ({ name, role, line }: One): string =>
  !isAgent(name) && role ? MAY[role] : role === "read" || line?.seat.place === "sees" ? MAY.read : MAY.work;

/** Where one reads more about them. */
export const pageOf = (name: string): string => (/^agents\/[^/]+$/.test(name) ? `/${name}` : isAgent(name) ? `/w/${name}` : `/journal?${new URLSearchParams({ by: name })}`);
