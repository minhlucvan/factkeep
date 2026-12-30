import { createContext, useMemo } from "react";

import type { TaskLine, Tasks } from "../../client/shapes.ts";
import { tasksOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";

/** The pieces of work whose own pages lie here, by the address of the page. */
export type WorkIn = Readonly<Record<string, TaskLine>>;
export const WorkContext = createContext<WorkIn>({});

export const byOwnPage = (lines: readonly TaskLine[]): WorkIn => Object.fromEntries(lines.flatMap((line) => (line.own_page ? [[line.own_page, line]] : [])));

/** The most that the server gives at once, the newest first. */
const MOST = "200";
/** Work lies among the pages of a place, and its line says how far it is, so that nobody takes it for one of them. */
export function useWorkIn(place: string, isAsked: boolean): WorkIn {
  const { value } = useAnswer<Tasks>(isAsked && place !== "" ? tasksOf({ page: place, limit: MOST }) : null);
  return useMemo(() => byOwnPage(value?.lines ?? []), [value]);
}
