import type { TaskLine } from "../../client/shapes.ts";
import { whoDid } from "../journal/index.tsx";
import { holderOf, labelOf, stageOf, type Said } from "../tasks/index.tsx";
import { askedIn, many, nameOf, wayName } from "../words.ts";

export type TaskRow = { id: string; name: string; label: Said; says: string[]; asks: string; at: string };

/** One task in the list. */
export function rowOf(line: TaskLine, me: string): TaskRow {
  const holder = holderOf(line);
  const by = whoDid(line.asked_by, me);
  const before = stageOf(line) === "blocked" ? (line.blocked_by?.length ?? 0) : 0;
  return {
    id: line.key,
    name: line.title,
    label: labelOf(line),
    says: [
      holder ? `${nameOf(holder.by)} works on it` : `for ${line.for ? nameOf(line.for) : "anyone"}`,
      line.scope ? `in ${wayName(line.scope)}` : "",
      before ? `after ${many(before, "task")}` : "",
      `asked by ${by === "You" ? "you" : by}`,
    ].filter(Boolean),
    asks: askedIn(line) ?? "",
    at: line.changed_at,
  };
}
