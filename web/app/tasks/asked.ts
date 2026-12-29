import type { Agents, AtWork, NewTask, Task } from "../../client/shapes.ts";
import { whoCanCome } from "../coming.ts";
import { isAgent } from "../words.ts";

/** A title is one line. */
export const oneLine = (words: string): string => words.replace(/\s+/g, " ").trim();

/** What someone asked for in one line. Their yes is the last step of it, as in the design. */
export const taskFor = (agent: string | null, words: string): NewTask => ({ name: "work", title: oneLine(words), goal: oneLine(words), after: [], ...(agent && { for: agent }), needs_yes: true });

/** So long a title made of someone's words may be. All of the words are the goal. */
const TITLE = 120;
export type Given = { who: string | null; page: string | null; until: string | null };
/** What someone wants, in their own words: the first sentence is the title. What an agent gives needs a yes, and what a person
 * does themself needs none. */
export function taskOfWords(words: string, { who, page, until }: Given): NewTask {
  const goal = words.trim();
  const letters = [...(goal.split(/[.!]\s|\n/)[0] ?? "").trim().replace(/[.]$/, "")];
  const title = letters.length > TITLE ? `${letters.slice(0, TITLE - 1).join("")}…` : letters.join("");
  return { name: "work", title, goal, after: [], ...(who && { for: who }), ...(page && { page }), ...(until && { until }), ...((!who || isAgent(who)) && { needs_yes: true as const }) };
}

/** The agents to whom a task can be given: whoever can come in, and does not only read. Of one without a handbook nobody
 * said that. */
export const takeTasks = (agents: Agents["agents"], pages: AtWork["agents"]): string[] =>
  whoCanCome(agents, pages).filter(({ approved, seat }) => approved === undefined || seat.place === "writes").map(({ agent }) => agent);

/** The same once more. What else belonged to the old task belongs to this one too, and it takes the pages as they are now. */
export function again({ title, goal, for: agent, scope, inputs = [] }: Pick<Task, "title" | "goal" | "for" | "scope" | "inputs">, words: string): NewTask {
  return {
    ...taskFor(agent ?? null, words),
    ...(goal !== title && { goal }),
    ...(scope && { scope }),
    ...(inputs.length > 0 && { inputs: inputs.map(({ key }) => ({ key })) }),
  };
}
