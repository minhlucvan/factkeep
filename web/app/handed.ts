import type { WorkPage } from "../client/handed.ts";
import type { Doc, Me, Page } from "../client/shapes.ts";
import { askedIn, nameOf, waitsWithPlan } from "./words.ts";

/** What stands beside a box, and whether it is not as it should be. */
export type SeenNote = { words: string; isBad: boolean };
export type SeenNotes = ReadonlyMap<string, SeenNote>;

/** The signs of the text are no words, and the server can have them where the page has none. */
const simple = (words: string): string => words.replace(/\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/[*_`~]/g, "").replace(/\s+/g, " ").trim();

/** Whether an agent handed something in, so that a box of which it said nothing is worth a word. */
const isIn = ({ boxes = [], task }: WorkPage): boolean => boxes.some(({ seen }) => seen) || (task.state === "done" && !!task.decide?.length);

/** What an agent saw, by the words of each box. They stand beside no other words. */
export function seenIn(work: WorkPage | undefined): SeenNotes {
  if (!work || !isIn(work)) return new Map();
  return new Map((work.boxes ?? []).map(({ box, seen }): [string, SeenNote] => [simple(box), seen ? { words: [`${seen.is ? "" : "Not true: "}${seen.saw || (seen.is ? "It is true" : "")}`.replace(/: $/, ""), nameOf(seen.by)].join(", "), isBad: !seen.is } : { words: "Nothing said about it", isBad: true }]));
}
export const noteOn = (words: string, notes: SeenNotes): SeenNote | undefined => notes.get(simple(words));

/** The boxes to look at first: those that are not true, and then those of which nobody said anything. A person who ticked one
 * looked at it. */
export function untrue(work: WorkPage): { box: string; says: string }[] {
  const notes = seenIn(work);
  const left = (work.boxes ?? []).filter(({ box, ticked }) => !ticked && noteOn(box, notes)?.isBad);
  return left.toSorted((one, other) => Number(!one.seen) - Number(!other.seen)).map(({ box }) => ({ box: simple(box), says: noteOn(box, notes)!.words }));
}

/** The task from which this draft came, by the key of the draft. */
export const taskOfDraft = (key: string): string | undefined => {
  const [, task] = /^sys\/drafts\/([^/]+\/.+)\/\d+$/.exec(key) ?? [];
  return task && `sys/tasks/${task}`;
};

/** Whether this is a page of work that nobody has put into another page, or the plan below one. Its way begins at Tasks. */
export const standsAtTasks = ({ key, work, job }: Pick<Page, "key" | "work" | "job">): boolean => (!!work && !key.includes("/")) || (job?.part === "plan" && key.split("/").length === 2);

/** Whether this page is work or its plan, wherever it stands. The list at the side has none of them, and marks Tasks. */
export const isMarkedAtTasks = ({ work, job }: Pick<Page, "work" | "job">): boolean => !!work || job?.part === "plan";

/** Whether there is a plan for this work, which stands with its task. An agent that works without one plans nothing. */
export const hasPlan = ({ is, approved }: Partial<Pick<NonNullable<Page["job"]>, "is" | "approved">>): boolean => approved != null || is === "plan_waits";

/** The words of an item in a list, without those of the lists in it. */
export const wordsOfItem = ({ content = [] }: Doc): string => saidIn(content[0] ?? { type: "" });
const saidIn = ({ text = "", content = [] }: Doc): string => text + content.map(saidIn).join("");

/** All that an agent wants to know. One that has no list asks with its own words. */
export function asked({ questions = [], task }: Pick<WorkPage, "questions" | "task">): { text: string; choices?: string[] }[] {
  if (questions.length) return questions.map(({ text, answers }) => ({ text, ...(answers?.length && { choices: answers }) }));
  const words = askedIn(task);
  return words === undefined ? [] : [{ text: words }];
}

export type Wants = "give" | "again" | "mine" | "plan" | "result";
/** What is to be done now, for the one line above the text. Mostly it is nothing, and then there is no line. With `isBlank`,
 * nobody has written a word yet. */
export function wants(work: WorkPage, me: Pick<Me, "name" | "role">, isBlank = false): Wants | undefined {
  const { task, is, writing, may_give, changed } = work;
  if (is === "done" || is === "dropped" || task.state === "done") return task.state === "done" && task.decide?.length ? "result" : undefined;
  if (waitsWithPlan(task)) return "plan";
  if (me.role === "read") return undefined;
  if (task.for === me.name) return "mine";
  if (!may_give) return undefined;
  return writing ? (isBlank ? undefined : "give") : changed ? "again" : undefined;
}
