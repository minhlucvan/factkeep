import type { NewTask, Task } from "../../client/shapes.ts";

/** One task that is not made yet. */
export type Piece = {
  title: string;
  text: string;
  /** Whoever comes first may take it, if this is empty. */
  agent: string;
  /** Together with the one above, or after it. For the first one it says nothing. */
  begins: "after" | "with";
};

/** What someone asks for on the page of a new task. What is `null` has no row there. */
export type Asked = {
  pieces: Piece[];
  needsYes: boolean;
  scope: string | null;
  /** One address in each line. */
  reads: string | null;
  /** The agent from whose page someone came, and the task that they ask for again. */
  wanted: string | null;
  like: string | null;
};

const EMPTY: Piece = { title: "", text: "", agent: "", begins: "after" };

/** The page before anyone typed. */
export function begun(wanted: string | null, like: string | null = null, task?: Pick<Task, "title" | "goal" | "for" | "scope" | "inputs" | "needs_yes">): Asked {
  const first = { ...EMPTY, ...(wanted && { agent: wanted }), ...(task && { title: task.title, text: task.goal === task.title ? "" : task.goal, agent: task.for ?? "" }) };
  const reads = task?.inputs?.map(({ key }) => key).join("\n") || null;
  return { pieces: [first], needsYes: task?.needs_yes === true, scope: task?.scope ?? null, reads, wanted, like };
}

/** What is kept while the page is not in sight. Nothing, if nobody typed or chose anything. */
export function typed(asked: Asked, before: Asked): string {
  const words = JSON.stringify(asked);
  return words === JSON.stringify(before) ? "" : words;
}

/** What the page shows: what someone typed here, or how it begins. */
export function isFor(words: string, before: Asked, wanted: string | null): Asked {
  if (!words) return before;
  const kept = JSON.parse(words) as Asked;
  if (before.like && kept.like !== before.like) return before;
  // What they typed stays, and the way that they came says who shall do it.
  return wanted && kept.wanted !== wanted ? changed({ ...kept, wanted }, 0, { agent: wanted }) : kept;
}

export const changed = (asked: Asked, at: number, now: Partial<Piece>): Asked => ({ ...asked, pieces: asked.pieces.map((one, place) => (place === at ? { ...one, ...now } : one)) });
export const pieceAt = (asked: Asked, at: number): Asked => ({ ...asked, pieces: asked.pieces.toSpliced(at, 0, EMPTY) });
export const without = (asked: Asked, at: number): Asked => ({ ...asked, pieces: asked.pieces.toSpliced(at, 1) });

/** A title is one line. */
export const oneLine = (words: string): string => words.replace(/\s+/g, " ").trim();

/** What the server makes of it, all or none. A task waits for all that began together before it. */
export function sent({ pieces, needsYes, scope, reads }: Asked): NewTask[] {
  const inputs = (reads ?? "").split("\n").map((line) => line.trim()).filter(Boolean).map((key) => ({ key }));
  let [before, together]: [string[], string[]] = [[], []];
  return pieces.map(({ title, text, agent, begins }, at) => {
    const name = `t${at + 1}`;
    if (at > 0 && begins === "after") [before, together] = [together, []];
    together.push(name);
    return {
      name,
      title: oneLine(title),
      goal: text.trim() || oneLine(title),
      after: before,
      ...(agent && { for: agent }),
      ...(scope?.trim() && { scope: scope.trim() }),
      ...(!before.length && inputs.length > 0 && { inputs }),
      ...(needsYes && { needs_yes: true as const }),
    };
  });
}
