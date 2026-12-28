import { expect, test } from "vitest";

import type { Agents, Members } from "../../client/shapes.ts";
import { agentsHere } from "./everyone.ts";

const line = (agent: string, more: object = {}) => ({ agent, seat: { place: "writes", tools: [], window: true }, stands: "team", quiet: true, ...more }) as unknown as Agents["agents"][number];
const members = { members: [{ name: "people/ana", role: "manage" }, { name: "agents/by-hand", role: "work" }] } as unknown as Members;

test("an agent belongs to the space with a login, with a yes, or while its handbook waits for one", () => {
  const agents = { agents: [line("agents/approved", { approved: 1 }), line("agents/by-hand"), line("agents/refused"), line("agents/waits", { waits: 1 })] } as Agents;
  expect(agentsHere(agents, members).map(({ agent }) => agent)).toEqual(["agents/approved", "agents/by-hand", "agents/waits"]);
});
