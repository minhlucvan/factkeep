import { useEffect } from "react";

import type { BundlePages, HarnessAgents, TaskStory } from "../../client/shapes.ts";
import { useAll } from "../parts.ts";
import { BROUGHT, harnessOf, taskOf } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { plainTitle } from "../words.ts";
import type { Harnessed, Stand } from "./talk.ts";

export type BroughtPage = BundlePages["pages"][number];
export const pageAddressOf = ({ bundle, name }: BroughtPage): string => `/${bundle}/${name}`;

/** The pages that approved plugins bring, and all agents that these plugins run. */
export function useHarnessed(): { pages: BroughtPage[]; agents: { page: BroughtPage; line: Harnessed }[]; isKnown: boolean } {
  const { value, why } = useAnswer<BundlePages>(BROUGHT);
  const pages = value?.pages.filter(({ shows }) => shows === "agents") ?? [];
  const { values, isAsking } = useAll<HarnessAgents>([...new Set(pages.map(({ bundle }) => bundle))].map(harnessOf));
  const agents = values.flatMap(({ bundle, agents }) => {
    const page = pages.find((one) => one.bundle === bundle);
    return page ? agents.map((line) => ({ page, line })) : [];
  });
  return { pages, agents, isKnown: why !== undefined || (value !== undefined && !isAsking) };
}

/** What a computer tells is not stored, so no news come of it. While somebody looks, this asks again and again. */
export function useAskingAgain(questions: readonly string[], every: number): void {
  const { answers } = useSpace();
  const all = questions.join("\n");
  useEffect(() => {
    const turn = setInterval(() => {
      if (document.visibilityState === "visible") for (const question of all.split("\n")) if (question) answers.again(question);
    }, every);
    return () => clearInterval(turn);
  }, [answers, all, every]);
}

/** What an agent works on now, in words. */
export function useJob({ work }: Harnessed, { is }: Stand): { name: string; task: string | undefined } | undefined {
  const task = is === "work" && work.at?.startsWith("sys/tasks/") ? work.at : undefined;
  const { value } = useAnswer<TaskStory>(task ? taskOf(task) : null);
  if (is !== "work") return undefined;
  return { name: task ? (value ? plainTitle(value.line.title) : "A task") : "Reads a message", task };
}
