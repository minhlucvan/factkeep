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
  const ended = happened.filter(({ what }) => what === "done");
  const enders = new Map(ended.flatMap(({ by, gave = [] }) => gave.map(({ key }) => [key, by] as const)));
  // After the yes a step names the page at its place, there where the draft was. What happened keeps the draft.
  for (const { name, gave: now = [] } of steps) {
    const last = ended.findLast(({ step }) => step === name);
    if (last?.gave?.length === now.length) for (const { key } of now) if (!enders.has(key)) enders.set(key, last.by);
  }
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
/** Which steps are a yes. The server says it with each step, and only where it is so: if it says it of none, the words that the
 * work keeps have to tell. Without them it is not known. */
export function yesesOf(steps: readonly RunStep[], words: readonly PageStep[] | undefined): readonly boolean[] | undefined {
  const isSaid = steps.some(({ is_yes: isYes }) => isYes);
  return isSaid ? steps.map(({ is_yes: isYes }) => isYes === true) : words?.map(({ is_yes: isYes }) => isYes === true);
}
/** Whether the yes about this result is still to come. It is the first one after its step that is not left out, as for the
 * server: a later one is about other results. Without the words of the steps nobody knows. */
export function hasYesAhead(steps: readonly RunStep[], words: readonly PageStep[] | undefined, key: string): boolean | undefined {
  const yeses = yesesOf(steps, words);
  if (!yeses) return undefined;
  const from = steps.findIndex(({ made }) => made?.some(({ what }) => what.key === key));
  if (from < 0 || LEFT_OUT.includes(steps[from]!.stage)) return false;
  const yes = steps.find(({ stage }, at) => at > from && yeses[at] === true && !LEFT_OUT.includes(stage));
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

/** At which of the approved steps this work stands, by the words of the step that it is at. `began` are the steps that it
 * keeps. The whole sentence counts, as the server counts it, and the same place goes first. */
export function standAt({ work, stage }: RunLine, began: readonly PageStep[], approved: readonly PageStep[]): number | undefined {
  if (!work || stage !== "going") return undefined;
  const place = Number(/^step-(\d+)$/.exec(work.step ?? "")?.[1]) - 1;
  const says = began[place]?.says;
  if (says === undefined) return undefined;
  if (approved[place]?.says === says) return place;
  const at = approved.findIndex((step) => step.says === says);
  return at < 0 ? undefined : at;
}

/** Whether nobody did this step, although the work went on. Whoever stops a work ends its open steps too, and each of them
 * says so with the same reason: nobody left those out. */
export const isLeftOut = ({ stage, why }: RunStep, { stopped }: Pick<RunStory, "stopped">): boolean =>
  stage === "skipped" || (stage === "dropped" && !(stopped && why?.endsWith(stopped.why)));

/** What whoever signs has to know of the steps before: which were left out, counted from 1, and how often one was sent back. */
export function beforeIt(run: RunStory): { left: number[]; back: number } {
  const left = run.steps.slice(0, placeNow(run)).flatMap((step, at) => (isLeftOut(step, run) ? [at + 1] : []));
  return { left, back: (run.happened ?? []).filter(({ what }) => what === "sent_back" || what === "refused").length };
}

/** Who sent this step back and why, as long as it is not done again. */
export function saidBack({ happened = [] }: RunStory, step: string): { by: string; why: string } | undefined {
  const last = happened.findLast(({ what, step: from, to }) => (what === "sent_back" ? to === step : from === step && (what === "refused" || what === "done" || what === "signed")));
  return last?.why && (last.what === "sent_back" || last.what === "refused") ? { by: last.by, why: last.why } : undefined;
}

/** Who signed this work last, and when, once it is over. As long as something is still to do, its steps say how it stands. */
export function signedBy(run: RunStory): { by: string; at: string } | undefined {
  if (run.stopped || placeNow(run) < run.steps.length) return undefined;
  const last = run.happened?.findLast(({ what }) => what === "signed" || what === "sent_back" || what === "refused");
  return last?.what === "signed" ? { by: last.by, at: last.at } : undefined;
}

/** One line of what happened: who, and what they did. `why` are the words of whoever did it. What was signed stands above, in
 * the list of what the work made. */
export type Told = { by: string; did: string; isStart: boolean; why?: string; at: string; gave: PageAt[] };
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
      // Who stopped it, and why, stands in the box.
      case "stopped":
        return undefined;
      // That someone began is seen above, and is no news once it is done.
      case "taken":
        return undefined;
    }
  };
  // The words of these say what is wrong. With the others they are a note that nobody has to read here.
  const says: readonly Happened["what"][] = ["sent_back", "refused", "skipped"];
  return happened.flatMap((one) => {
    const words = did(one);
    return words === undefined ? [] : [{ by: one.by, did: words, isStart: one.what === "started", at: one.at, gave: one.what === "signed" ? [] : (one.gave ?? []), ...(one.why && says.includes(one.what) && { why: one.why }) }];
  });
}
