/** All that the app knows of the doors for work that is a page. The server half is still being made, so what it calls these
 * things stands here and nowhere else. The shapes are those of `crates/team/src/shapes/handing.rs`. */
import type { PageAt, TaskIs, TaskLine } from "./shapes.ts";

/** What an agent wants to know before it begins, with what one can choose from. */
export type WorkQuestion = { text: string; answers?: string[] };
export type BoxSeen = { box: string; is: boolean; saw?: string; by: string; at: string };
/** One box on this version of the page, with what an agent said about it when it handed in. */
export type BoxShown = { box: string; heading?: string; ticked: boolean; seen?: BoxSeen };
/** The page that the work follows. `works_by` is the version of whoever works on it, or did. */
export type FollowedPage = { page?: PageAt; title?: string; approved: boolean; missing?: "gone" | "closed"; works_by?: number };
/** The field `work` of a page: it is the own page of this task. `order` is the version that counts, `changed` who else wrote
 * since, and `may_give` says that this person can hand it over and that there is something to hand over. */
export type WorkPage = {
  task: TaskLine;
  is: TaskIs;
  writing: boolean;
  may_give: boolean;
  order?: { version: number; by: string; at: string };
  changed?: { version: number; by: string; at: string };
  works_by?: number;
  follows?: FollowedPage;
  boxes_to_add: number;
  boxes?: BoxShown[];
  questions?: WorkQuestion[];
};

export type Sent = { path: string; body: object };
/** A task with its page, empty and not handed over. It answers with the job. */
export const beginWork = (title: string, below: string): Sent => ({ path: "/v1/do/job.begin", body: { title, writing: true, ...(below && { below }) } });
/** Hands over exactly this version of the page. With `isPlanned`, an agent writes a plan first and waits for the yes. */
export const give = (task: string, page: number, isPlanned = false): Sent => ({ path: "/v1/do/task.give", body: { task, saw: page, ...(isPlanned && { plan: true }) } });
/** The answers of a person. With none, the agent begins with what is there. */
export const answerAll = ({ key, version }: PageAt, answers: readonly { question: string; answer: string }[]): Sent => ({ path: "/v1/do/task.answer", body: { task: key, saw: version, text: "", answers, drop: false } });
/** The answer to words that are no list of questions. */
export const answerWords = ({ key, version }: PageAt, text: string): Sent => ({ path: "/v1/do/task.answer", body: { task: key, saw: version, text, drop: false } });
