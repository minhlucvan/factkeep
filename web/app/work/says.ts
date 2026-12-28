import type { Happened, PageAt, PageStep, Result, RunLine, RunStep, RunStory } from "../../client/shapes.ts";
import { isAgent, nameOf } from "../words.ts";

const OVER: readonly RunStep["stage"][] = ["passed", "skipped", "dropped"];

/** The place of the step that this work is at. If all are over it is behind the last one. */
export function placeNow({ work, steps }: RunStory): number {
  const named = steps.findIndex(({ name }) => name === work?.step);
  if (named >= 0) return named;
  const open = steps.findIndex(({ stage }) => !OVER.includes(stage));
  return open < 0 ? steps.length : open;
}

/** What a work waits for. `why` can be the words of an agent, so it is shown as a quotation. */
export type Turn =
  | { is: "stopped"; by: string; why: string }
  | { is: "over" }
  | { is: "undecided"; pages: PageAt[] }
  | { is: "nobody"; left?: string; isYes: boolean }
  | { is: "stuck"; who: string; why: string; task: string }
  | { is: "agent"; who: string; isAtWork: boolean }
  | { is: "other"; who: string }
  | { is: "mine"; isYes: boolean }
  /** It is not known whether the step is a yes, and so not what one can do. */
  | { is: "unknown" };

/** Whose turn it is. Whether the step is a yes stands in the approved words, which come with another answer. */
export function turnOf(run: RunStory, me: string, isYes: boolean | undefined): Turn {
  if (run.stopped) return { is: "stopped", by: run.stopped.by, why: run.stopped.why };
  const step = run.steps[placeNow(run)];
  if (!step || run.work?.stage === "done") return { is: "over" };
  if (step.stage === "undecided") return { is: "undecided", pages: step.decide ?? [] };
  const who = run.work?.who;
  if (isYes === undefined && (!who || who === me)) return { is: "unknown" };
  if (!who) return { is: "nobody", isYes: isYes === true, ...(step.for && { left: step.for }) };
  if (who === me) return { is: "mine", isYes: isYes === true };
  if (!isAgent(who)) return { is: "other", who };
  if (step.stage === "waiting") return { is: "stuck", who, why: step.why ?? "", task: step.task };
  return { is: "agent", who, isAtWork: step.stage === "claimed" };
}

export type Made = Result & { by?: string };
/** All that this work made, each once and at its newest version. What the next yes is about says best where it goes. The name
 * is that of whoever ended its step last. A step can have several people, and parts that others did, so where nobody is
 * known there is no name. */
export function madeBy({ steps, sign = [], happened = [] }: RunStory): Made[] {
  const enders = new Map(happened.flatMap(({ what, by, gave = [] }) => (what === "done" ? gave.map(({ key }) => [key, by] as const) : [])));
  const all = new Map<string, Made>();
  for (const { made = [] } of steps)
    for (const one of made) {
      const by = enders.get(one.what.key);
      all.set(one.what.key, { ...one, ...(by && { by }) });
    }
  for (const one of sign) all.set(one.what.key, { ...all.get(one.what.key), ...one });
  return [...all.values()];
}

const LEFT_OUT: readonly RunStep["stage"][] = ["skipped", "dropped"];
/** Whether the yes about this result is still to come. It is the first one after its step that is not left out, as for the
 * server: a later one is about other results. Without the words of the steps nobody knows. */
export function hasYesAhead(steps: readonly RunStep[], words: readonly PageStep[] | undefined, key: string): boolean | undefined {
  if (!words) return undefined;
  const from = steps.findIndex(({ made }) => made?.some(({ what }) => what.key === key));
  if (from < 0 || LEFT_OUT.includes(steps[from]!.stage)) return false;
  const yes = steps.find(({ stage }, at) => at > from && words[at]?.is_yes === true && !LEFT_OUT.includes(stage));
  return yes !== undefined && yes.stage !== "passed" && yes.stage !== "undecided";
}

/** The same for what a signature is about, and nothing else: a person signs what they see. */
export const toSign = (run: RunStory): Made[] => (run.sign ?? []).map((one) => madeBy(run).find(({ what }) => what.key === one.what.key) ?? one);

/** The signature for exactly these results, at the versions and the places that were shown. */
export const signed = (run: string, step: string, results: readonly Result[]) => ({
  run,
  step,
  results: results.map(({ what, place }) => ({ key: what.key, saw: what.version, ...(place !== undefined && { place }) })),
});

export const above = (key: string): string => key.split("/").slice(0, -1).join("/");
/** Where a result goes below another page. It keeps the name that it would have at its place of before. */
export const below = (page: string, name: string): string => `${page}/${name}`;

/** How much work stands at one of the approved steps, in the lines of the list. One that began with older steps is found by
 * the words of its step, as the server counts it. */
export const standAt = (runs: readonly RunLine[], version: number, steps: readonly PageStep[], place: number): RunLine[] =>
  runs.filter(({ work, playbook, stage }) => {
    if (!work || stage !== "going") return false;
    return playbook.version === version ? work.step === `step-${place + 1}` : steps.findIndex(({ title }) => title === work.doing) === place;
  });

/** One line of what happened: who, and what they did. `why` are the words of whoever did it. */
export type Told = { by: string; did: string; why?: string; at: string; gave: PageAt[] };
export function trailOf({ happened = [], steps }: RunStory): Told[] {
  const place = (name: string | undefined) => steps.findIndex((step) => step.name === name) + 1;
  const did = ({ what, step, to }: Happened): string | undefined => {
    switch (what) {
      case "started":
        return "started it";
      case "done":
        return `finished step ${place(step)}`;
      case "signed":
        return "signed it";
      case "given":
        return `gave step ${place(step)} to ${nameOf(to ?? "")}`;
      case "sent_back":
        return `sent it back to step ${place(to)}`;
      case "refused":
        return `said no to step ${place(step)}`;
      case "skipped":
        return `left out step ${place(step)}`;
      case "stopped":
        return "stopped it";
      // That someone began is seen above, and is no news once it is done.
      case "taken":
        return undefined;
    }
  };
  // The words of these say what is wrong. With the others they are a note that nobody has to read here.
  const says: readonly Happened["what"][] = ["sent_back", "refused", "skipped", "stopped"];
  return happened.flatMap((one) => {
    const words = did(one);
    return words === undefined ? [] : [{ by: one.by, did: words, at: one.at, gave: one.gave ?? [], ...(one.why && says.includes(one.what) && { why: one.why }) }];
  });
}
