import type { AboutStep, PlanShown } from "../client/jobs.ts";
import type { Doc } from "../client/shapes.ts";
import { nameOf, sentence } from "./words.ts";

const called = ({ title }: { title: string }): string => `“${title}”`;
const some = (count: number, one: string, more: string): string => (count === 1 ? `One ${one}` : `${count} ${more}`);
const stepOf = ({ step, why }: AboutStep): string => `Step ${step}: ${sentence(why)}`;

/** What a yes to this plan does, in sentences. `me` is whoever reads it. */
export function planSays({ steps, questions, goes = [], unsure }: PlanShown, me: string): string[] {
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
    ...unsure.map(stepOf),
  ];
}

/** Why nobody can start it, or this person cannot. */
export function whyNotStart({ stops = [], may_start: may }: PlanShown): string | undefined {
  if (stops.length) return `It cannot start yet. ${stops.map(stepOf).join(" ")}`;
  return may ? undefined : "Only a person who may approve can start it.";
}

/** The lines below a step that the server reads: small on the page, and still words that one can change. */
const READ = /^(Writes|After|Needs|Not by|New agent):/;
export const isReadLine = (line: string): boolean => READ.test(line);

const wordsIn = ({ text = "", content = [] }: Doc): string => text + content.map(wordsIn).join("");
/** The titles of the steps: the first list with numbers, and in each what is bold, or else its first sentence. */
export function stepsIn(parts: readonly Doc[]): string[] {
  const list = parts.find(({ type }) => type === "orderedList");
  return (list?.content ?? []).map(({ content: [first] = [] }) => {
    const words = first?.content ?? [];
    const bold = words.filter(({ marks }) => marks?.some(({ type }) => type === "bold")).map(({ text = "" }) => text).join("");
    return (bold || (/^.*?[.!?](?=\s|$)/.exec(words.map(wordsIn).join(""))?.[0] ?? words.map(wordsIn).join(""))).trim().replace(/\.$/, "");
  });
}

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

/** Goes to a step of the text in which this link stands. */
export function toStep(link: Element, step: number): void {
  const text = link.closest(".ProseMirror, .page-text");
  text?.querySelector(":scope > ol")?.children[step]?.scrollIntoView({ block: "center", behavior: "smooth" });
}
