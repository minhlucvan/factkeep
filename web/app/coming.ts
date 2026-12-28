import type { Agents, AtWork } from "../client/shapes.ts";

/** The agents that can come in, so that something can be asked of them or given to them. One with a yes to its handbook
 * can. One that was made by hand has no handbook, and can too. One whose handbook waits, or got a no, cannot, and whatever
 * it is given would wait for ever: `pages` says which of them have a handbook at all. */
export function whoCanCome(agents: Agents["agents"], pages: AtWork["agents"]): Agents["agents"] {
  const hasPage = new Set(pages.filter(({ version }) => version !== undefined).map(({ key }) => key));
  return agents.filter(({ agent, approved, waits, stands }) => stands !== "out" && (approved !== undefined || (waits === undefined && !hasPage.has(agent))));
}

/** A command that waits for work asks at least every 100 seconds, and the server writes down once a minute that it heard
 * an agent. One that was silent for longer than both may work, or its window is closed: nobody can know. */
const SILENT = 3 * 60_000;
export const isSilent = (heard_at: string, now: number): boolean => now - Date.parse(heard_at) > SILENT;
