/** All that the app knows of the doors for jobs and their plans. The server half is still being made, so what it calls these
 * things stands here and nowhere else. The shapes are those of `crates/team/src/shapes/plans.rs`. */
import type { PageAt, TaskLine } from "./shapes.ts";

export type JobIs = "asked" | "plans" | "plan_waits" | "works" | "last_look" | "done" | "dropped";
/** The field `job` of a page: it is the plan of a job, or the page of the job itself. */
export type PageJob = { task: string; title: string; part: "task" | "plan"; is: JobIs; approved?: { version: number; by: string; at: string } | null; may_start?: boolean };

/** One step. `after` and `needs` count steps and questions from 1. `who` is a person who must do it, and never an agent.
 * A place is
 * `proposed` if the plan names none: `unsure` says so in words. `was` is the title that it had in the approved plan, and `will` is what a yes does with it. */
export type PlanStep = { name: string; title: string; says: string; who?: string; writes: { key: string; is_new: boolean; proposed?: boolean }[]; after: number[]; needs: number[]; not_by?: number[]; was?: string; will: "begin" | "stay" | "change" | "is_done" };
/** What its writer needs to know. `holds` counts the steps that wait for the answer. */
export type PlanQuestion = { number: number; text: string; choices?: string[]; holds: number[]; answer?: { question: string; answer: string; by: string; at: string } };
export type AboutStep = { step: number; why: string };
/** A plan as the server understood it. `seal` is what a yes names, `before` the version to compare with, `goes` the tasks that
 * the yes takes away, `agents` those that it adds, `unsure` what was not understood
 * and what that means (it stops nothing), and `stops` why nobody can start it. Step 0 is the plan as a whole. */
export type PlanShown = {
  page: PageAt;
  by: string;
  at: string;
  seal: string;
  before?: number;
  approved?: { page: PageAt; by: string; at: string; tasks: Record<string, string> };
  steps: PlanStep[];
  goes?: { task: string; title: string; in_work?: string }[];
  questions: PlanQuestion[];
  agents?: PageAt[];
  unsure: AboutStep[];
  stops?: AboutStep[];
  may_start: boolean;
};
export type Handed = { by: string; to: string; why: string; at: string };
/** The line of a task as everywhere, with who works on it or did so last, why it waits, and what it gave. */
export type JobTask = TaskLine & { plan_step: string; who?: string; handed?: Handed[]; why?: string; gave: PageAt[] };
export type JobShown = { task: string; version: number; title: string; want: string; done_when: string[]; asked_by: string; for?: string; who?: string; handed?: Handed[]; page?: PageAt; is: JobIs; note?: string; plan?: PlanShown; tasks: JobTask[] };

/** A job with its plan, by the job or any task from the plan. */
export const jobOf = (task: string): string => `/v1/job?task=${encodeURIComponent(task)}`;

/** What is sent, and where to. Each of these answers with the job. */
type Sent = { path: string; body: object };
/** The words go as they are. If they begin with `@penna`, the server gives the job to that one. */
export const begin = (text: string, below: string): Sent => ({ path: "/v1/do/job.begin", body: { text, plan: true, ...(below && { below }) } });
/** The yes to exactly the plan that was shown. */
export const start = (task: string, { page, seal, agents }: PlanShown): Sent => ({ path: "/v1/do/plan.start", body: { task, saw: page.version, seal, ...(agents?.length && { agents }) } });
/** What should be different: about the words `at`, or said in an open thread. */
export const CHANGE = "/v1/do/plan.change";
export const change = (task: string, saw: number, text: string, { at, thread }: { at?: object | undefined; thread?: string } = {}): Sent => ({ path: CHANGE, body: { task, saw, text, ...(at && { at }), ...(thread && { thread }) } });
export const answer = (task: string, question: string, words: string): Sent => ({ path: "/v1/do/plan.answer", body: { task, question, answer: words } });

/** Whether this page is a plan, and whose. */
export const planOf = ({ job }: { job?: PageJob | null }): PageJob | undefined => (job?.part === "plan" ? job : undefined);
/** Whether somebody still plans, or the plan waits: what a person says about it then changes it. */
export const isPlanned = ({ is }: { is: JobIs }): boolean => is === "asked" || is === "plans" || is === "plan_waits";
