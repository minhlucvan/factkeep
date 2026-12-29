import type { AboutStep, PlanShown } from "../client/jobs.ts";
import type { Doc } from "../client/shapes.ts";
import { large, nameOf, sentence } from "./words.ts";

const called = ({ title }: { title: string }): string => `“${title}”`;
const some = (count: number, one: string, more: string): string => (count === 1 ? `One ${one}` : `${count} ${more}`);
const stepOf = ({ step, why }: AboutStep): string => `${step ? `Step ${step}: ` : ""}${sentence(large(why))}`;

/** What a yes to this plan does, in sentences. `me` is whoever reads it. */
export function planSays({ steps, questions, goes = [] }: PlanShown, me: string): string[] {
  const all = (will: PlanShown["steps"][number]["will"]) => steps.filter((one) => one.will === will);
  const [begin, stay, change, done] = [all("begin"), all("stay"), all("change"), all("is_done")];
  const open = questions.filter(({ answer }) => !answer).flatMap(({ holds }) => holds);
  return [
    ...(begin.length ? [`${some(begin.length, "task begins", "tasks begin")}.`] : []),
    ...begin.flatMap((one) => (one.who ? [`${one.who === me ? "You do" : `${nameOf(one.who)} does`} ${called(one)}.`] : [])),
    ...steps.filter(({ will }, at) => will !== "is_done" && open.includes(at + 1)).map((one) => `${called(one)} waits until its question has an answer.`),
    ...change.map((one) => `${called(one)} goes on in other words.${one.was ? ` It was called “${one.was}”.` : ""}`),
    ...(stay.length ? [`${some(stay.length, "task goes on as it is", "tasks go on as they are")}.`] : []),
    ...(done.length ? [`${some(done.length, "task is done and stays", "tasks are done and stay")}.`] : []),
    ...goes.map((one) => `${called(one)} is taken away.${one.in_work ? ` ${nameOf(one.in_work)} works on it now, and that work is lost.` : ""}`),
  ];
}

/** Why nobody can start it, or this person cannot. */
export function whyNotStart({ stops = [], may_start: may }: PlanShown): string | undefined {
  if (stops.length) return `It cannot start yet. ${stops.map(stepOf).join(" ")}`;
  return may ? undefined : "Only a person who may approve can start it.";
}

/** What stands beside each step, in their order, and `above` all of them. `all` has every note with the number of its step. */
export type Notes = { beside: string[][]; above: string[]; all: string[] };

/** What the server did not understand, and the places that it proposes, so that nobody approves them unseen. `own` is the
 * page of the job: a step without a place gets that one. */
export function notesOf({ steps, unsure }: PlanShown, parts: readonly Doc[], own: { key: string; title: string } | undefined): Notes {
  const items = stepItems(parts);
  const isSame = items.length === steps.length;
  const isProposed = ({ writes, who }: PlanShown["steps"][number], at: number) => own !== undefined && !who && writes.length === 1 && writes[0]!.key === own.key && !(isSame && writesTo(items[at]!, own.key));
  const found = [
    ...steps.flatMap((one, at) => (isProposed(one, at) ? [{ step: at + 1, why: `Proposed place: “${own!.title}” and below` }] : [])),
    ...unsure,
  ];
  const isBeside = ({ step }: AboutStep) => isSame && step > 0 && step <= steps.length;
  const numbers = [...new Set(found.filter(isBeside).map(({ step }) => step))].sort((one, other) => one - other);
  return {
    beside: isSame ? steps.map((_, at) => found.filter(({ step }) => step === at + 1).map(({ why }) => sentence(large(why)))) : [],
    above: [...found.filter((one) => !isBeside(one)).map(stepOf), ...(numbers.length ? [`There is a note at ${numbers.length === 1 ? "step" : "steps"} ${numbers.join(", ").replace(/, (\d+)$/, " and $1")}.`] : [])],
    all: found.map(stepOf),
  };
}

/** The lines below a step that the server reads: small on the page, and still words that one can change. */
const READ = /^(Writes|After|Needs|Not by|New agents?):/i;
export const isReadLine = (line: string): boolean => READ.test(line);

const wordsIn = ({ text = "", content = [] }: Doc): string => text + content.map(wordsIn).join("");
const linksIn = ({ marks = [], content = [] }: Doc): string[] => [...marks.filter(({ type }) => type === "link").map(({ attrs }) => String(attrs?.["href"] ?? "")), ...content.flatMap(linksIn)];
const linesIn = (one: Doc): Doc[] => (one.type === "paragraph" ? [one] : (one.content ?? []).flatMap(linesIn));
/** Whether one of its lines names this place. */
const writesTo = (item: Doc, key: string): boolean => linesIn(item).some((line) => /^Writes:/i.test(wordsIn(line)) && linksIn(line).some((href) => href.replace(/^\/(pages\/)?/, "") === key));

const ASKS = /[?？؟]\s*$/;
const asks = (item: Doc): boolean => ASKS.test(wordsIn(linesIn(item)[0] ?? { type: "" }));
/** The steps as they stand in the text: the lists with numbers, without questions and without what is below “Done when”. */
export function stepItems(parts: readonly Doc[]): Doc[] {
  let isDone = false;
  return parts.flatMap((one) => {
    if (one.type === "heading") isDone = /^done when:?$/i.test(wordsIn(one).trim());
    const items = one.type === "orderedList" && !isDone ? (one.content ?? []) : [];
    return items.every(asks) ? [] : items;
  });
}

/** The titles of the steps: what is bold at the beginning, or else the first sentence. */
export const stepsIn = (parts: readonly Doc[]): string[] =>
  stepItems(parts).map(({ content: [first] = [] }) => {
    const words = first?.content ?? [];
    const bold = words.filter(({ marks }) => marks?.some(({ type }) => type === "bold")).map(({ text = "" }) => text).join("");
    const all = words.map(wordsIn).join("");
    return (bold || (/^.*?[.!?](?=\s|$)/.exec(all)?.[0] ?? all)).trim().replace(/\.$/, "");
  });

/** Where such a line names steps, by title or by number, counted from 0. */
export function stepsNamed(line: string, titles: readonly string[]): { from: number; to: number; step: number }[] {
  if (!/^(After|Not by):/.test(line)) return [];
  const lower = line.toLowerCase();
  const found = titles.flatMap((title, step) => {
    const from = title ? lower.indexOf(title.toLowerCase(), line.indexOf(":") + 1) : -1;
    return from < 0 ? [] : [{ from, to: from + title.length, step }];
  });
  // A title can be a part of another one, and then the longer one is meant.
  const apart = found.filter((one) => !found.some((other) => other !== one && other.from <= one.from && other.to >= one.to && other.to - other.from > one.to - one.from));
  if (apart.length) return apart.sort((one, other) => one.from - other.from);
  return [...line.matchAll(/\d+/g)].flatMap(({ 0: number, index }) => (titles[Number(number) - 1] === undefined ? [] : [{ from: index, to: index + number.length, step: Number(number) - 1 }]));
}

/** Goes to the step with this title in the text in which the link stands. */
export function toStep(link: Element, title: string): void {
  const text = link.closest(".ProseMirror, .page-text");
  const all = [...(text?.querySelectorAll(":scope > ol > li") ?? [])];
  all.find((one) => one.textContent.trim().startsWith(title))?.scrollIntoView({ block: "center", behavior: "smooth" });
}
