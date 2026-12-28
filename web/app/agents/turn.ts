import type { PageSteps, PageStepsRead, RunLine } from "../../client/shapes.ts";
import { folderAddress } from "../questions.ts";
import { followed } from "../starting.tsx";
import { nameOf } from "../words.ts";

export type Turn = { run: string; name: string; to: string; says: string; at: string; doing: string | undefined; isOwn: boolean };

/** The work of this agent: what is at a step of its own, and what it leads. `stepsOf` gives the steps of a page, and `keptBy`
 * those that a work began with, if the page has newer ones. */
export function worksFor(agent: string, runs: readonly RunLine[], stepsOf: (page: string) => PageSteps | undefined, keptBy: (playbook: RunLine["playbook"]) => PageStepsRead | undefined = () => undefined): Turn[] {
  return runs.flatMap((one) => {
    const { run, playbook, work } = one;
    const page = followed(one);
    if (!work || page === undefined) return [];
    const known = stepsOf(page)?.approved;
    // Work keeps the steps with which it began, and newer ones say nothing about it.
    const steps = known?.version === playbook.version ? known.steps : keptBy(playbook);
    const isOwn = work.who === agent;
    if (!isOwn && steps?.lead !== agent) return [];
    const step = /^step-(\d+)$/.exec(work.step ?? "")?.[1];
    return [{ run, name: work.title, to: folderAddress(work.page.key), says: isOwn ? (work.doing ?? "") : `leads it, now with ${work.who ? nameOf(work.who) : "nobody"}`, at: step ? `step ${step}${steps ? ` of ${steps.steps.length}` : ""}` : "", doing: work.doing, isOwn }];
  });
}
