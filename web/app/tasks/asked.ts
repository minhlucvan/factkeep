import type { NewTask, Task } from "../../client/shapes.ts";

/** A title is one line. */
export const oneLine = (words: string): string => words.replace(/\s+/g, " ").trim();

/** What someone asked for in one line. Their yes is the last step of it, as in the design. */
export const taskFor = (agent: string | null, words: string): NewTask => ({ name: "work", title: oneLine(words), goal: oneLine(words), after: [], ...(agent && { for: agent }), needs_yes: true });

/** The same once more. What else belonged to the old task belongs to this one too, and it takes the pages as they are now. */
export function again({ title, goal, for: agent, scope, inputs = [] }: Pick<Task, "title" | "goal" | "for" | "scope" | "inputs">, words: string): NewTask {
  return {
    ...taskFor(agent ?? null, words),
    ...(goal !== title && { goal }),
    ...(scope && { scope }),
    ...(inputs.length > 0 && { inputs: inputs.map(({ key }) => ({ key })) }),
  };
}
