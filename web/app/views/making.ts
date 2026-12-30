import type { NewTask, TaskLine } from "../../client/shapes.ts";
import type { ViewLine } from "../../client/views.ts";
import { taskOfWords } from "../task-asked.ts";
import { holderOf, stageOf } from "../task-says.ts";
import { nameFrom, nameOf } from "../words.ts";

/** A view that an agent was asked for, or a change of one. Its place is the address of the view, so the draft comes there and
 * the agent writes nowhere else. It needs no yes itself, because the view waits for one. */
export function askFor(words: string, view: string, { who = null, isNew = false }: { who?: string | null; isNew?: boolean } = {}): NewTask {
  const { needs_yes: _, ...task } = taskOfWords(words, { who, page: null, until: null });
  const what = isNew ? `Make a view of this at \`${view}\`` : `This is about the view \`${view}\`. Change it so`;
  return { ...task, name: "view", scope: view, goal: `${task.goal}\n\n${what}, as the manual says under \`views\`. Give your claim as \`held\` with \`view.save\`, so that whoever asked sees the draft.` };
}

/** An address for a new view. The letters are there because somebody may have a draft of that name that this person does not see. */
export const addressFor = (words: string, letters: string): string => `views/${[nameFrom(taskOfWords(words, { who: null, page: null, until: null }).title), letters].join("-")}`;

/** What keeps the version that this person looks at only for themselves. It is a new page on their desk, so it sends no
 * `saw`: there is no version of their own copy to expect yet. */
export const onlyForMe = (view: string, file: string): { path: string; body: { view: string; file: string; only_for_me: true } } => ({
  path: "/v1/do/view.save",
  body: { view, file, only_for_me: true },
});

/** The views that agents were asked for and that are not there yet. */
export const comingIn = (tasks: readonly TaskLine[], views: readonly ViewLine[]): TaskLine[] =>
  tasks.filter((task) => task.state !== "done" && stageOf(task) !== "dropped" && !views.some(({ view }) => view === task.scope));

/** How far it is, in a few words. */
export function saysOf(task: TaskLine): string {
  const by = holderOf(task)?.by;
  if (by) return `${nameOf(by)} makes it`;
  return stageOf(task) === "waiting" ? "Waits for an answer" : task.for ? `${nameOf(task.for)} has not begun` : "Nobody has begun";
}
