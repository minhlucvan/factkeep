import { useState } from "react";

import { type Handed, isPlanned, jobOf, type JobShown, type JobTask, type PlanShown } from "../../client/jobs.ts";
import type { TaskLine, TaskStory } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { useTalk } from "../page/index.tsx";
import { taskOf } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { ago, askedIn, isAgent, nameOf, sentence, wholeTime } from "../words.ts";
import { useTaskActs } from "./moving.ts";
import { useNames } from "./names.ts";
import { dayName, doerName, STANDS } from "./people.ts";
import type { Said } from "./says.ts";
import { TaskWindow } from "./window.tsx";
import { Written } from "./words.tsx";

/** Whether somebody wants a plan for this task, also before there is one. */
export const isJob = ({ task }: TaskStory): boolean => task.plan != null;

const doneOf = (all: readonly JobTask[]): number => all.filter(({ is }) => is === "done").length;

/** What happens with it now. What needs a person comes first. */
export function jobSays({ is, who, plan, tasks }: JobShown, line: TaskLine): Said {
  if (is === "done") return { words: "Done", tone: "green" };
  if (is === "dropped") return { words: "Dropped", tone: "grey" };
  if (askedIn(line) !== undefined) return { words: `${who ? nameOf(who) : "An agent"} asks something`, tone: "yellow" };
  if (is === "plan_waits") return { words: `${plan?.approved ? "A new version of the plan" : "The plan"} waits for ${plan?.may_start ? "you" : "a yes"}`, tone: "yellow" };
  const waits = tasks.filter((one) => one.is === "waits").length;
  if (waits) return { words: waits === 1 ? "One task waits for a person" : `${waits} tasks wait for a person`, tone: "yellow" };
  if (is === "works") return { words: `The work goes on, ${doneOf(tasks)} of ${tasks.length} done`, tone: "blue" };
  if (is === "last_look") return { words: "All tasks are over. Your agents sum it up", tone: "blue" };
  return is === "plans" ? { words: "Your agents write the plan", tone: "blue" } : { words: "An agent begins with it soon", tone: "grey" };
}

/** The whole job on one page: what is wanted, when it is done, its plan, and how far each task from the plan is. */
export function Job({ job, line }: { job: JobShown; line: TaskLine }) {
  const { plan, tasks, done_when: checks, page } = job;
  const { part: talk } = useTalk(plan !== undefined || page !== undefined);
  const handed = [...(job.handed ?? []).map((one) => ({ ...one, what: job.title })), ...tasks.flatMap(({ title, handed = [] }) => handed.map((one) => ({ ...one, what: title })))].sort((one, other) => Date.parse(one.at) - Date.parse(other.at));
  const status = jobSays(job, line);
  const facts: Property[] = [
    { id: "status", name: "Status", sign: "choice", value: <Label tone={status.tone}>{status.words}</Label> },
    { id: "by", name: "Asked by", sign: "person", value: <bdi>{nameOf(job.asked_by)}</bdi> },
    ...(line.until ? [{ id: "until", name: "Until", sign: "calendar" as const, value: dayName(line.until) }] : []),
  ];
  return (
    <div className="job">
      <Properties all={facts} />
      <h2>What we want</h2>
      <p className="task-text">
        <Written words={job.want} />
      </p>
      {checks.length > 0 && (
        <>
          <h2>Done when</h2>
          <ul className="done-when">
            {checks.map((words, at) => (
              <li key={at}>
                <Written words={words} />
              </li>
            ))}
          </ul>
        </>
      )}
      {plan && (
        <>
          <h2>Pages in this task</h2>
          <PlanRow plan={plan} waits={job.is === "plan_waits"} />
          {/* While the plan waits, its questions stand on it, and nobody is asked twice. */}
          {!isPlanned(job) && talk && <talk.Questions task={job.task} page={plan.page} all={plan.questions.filter(({ answer }) => !answer)} />}
        </>
      )}
      {tasks.length > 0 && <FromPlan name={job.task} tasks={tasks} />}
      {(page || handed.length > 0) && <h2>Comments</h2>}
      {handed.map((one) => (
        <HandedOver key={`${one.at} ${one.what}`} one={one} />
      ))}
      {page && talk && <talk.AllTalk page={page.key} />}
    </div>
  );
}

function PlanRow({ plan: { page, approved, may_start: mayStart }, waits }: { plan: PlanShown; waits: boolean }) {
  const { href, onOpen } = useGoing().link(pageAddress(page.key));
  const says = waits ? `It waits for ${mayStart ? "your yes" : "the yes of a person"}` : approved ? `${nameOf(approved.by)} approved it` : "Your agents write it";
  return (
    <a className="plan-row" href={href} onClick={onOpen}>
      <Sign name="doc" />
      <span>
        <b>Plan</b>
        <small>{says}</small>
      </span>
      <span className="soft">{waits ? "Read it" : approved ? "Approved" : ""}</span>
    </a>
  );
}

function FromPlan({ name, tasks }: { name: string; tasks: readonly JobTask[] }) {
  const acts = useTaskActs([jobOf(name), taskOf(name)]);
  const called = useNames(tasks.flatMap(({ gave }) => gave.map(({ key }) => key)));
  const [open, setOpen] = useState<string>();
  return (
    <>
      <div className="job-head">
        <h2>Tasks from the plan</h2>
        <span className="soft">{`${doneOf(tasks)} of ${tasks.length} done`}</span>
      </div>
      <ul className="tls" aria-label="Tasks from the plan">
        {tasks.map((one) => (
          <OneStep key={one.key} one={one} called={called} onOpen={() => setOpen(one.key)} />
        ))}
      </ul>
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
    </>
  );
}

/** One task from the plan: what it is, quietly who does it, why it waits, what came out of it and how far it is. */
function OneStep({ one: { key: task, title, who: agent, for: given, is, why, gave }, called, onOpen }: { one: JobTask; called: (key: string) => string; onOpen: () => void }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const way = link(taskAddress(task));
  const who = agent ?? given;
  const stands = STANDS[is ?? "to_do"];
  return (
    <li className="tl">
      <div className="w">
        <a
          href={way.href}
          onClick={(event) => {
            if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return way.onOpen(event);
            event.preventDefault();
            onOpen();
          }}
        >
          <b>
            <Written words={title} />
          </b>
        </a>
        {why && (
          <small className="asks-you">
            <Written words={why} />
          </small>
        )}
      </div>
      <span className="tr">
        {who && (
          <small className="soft">
            <bdi>{`${doerName(who, me.name)}${is === "in_work" && isAgent(who) ? ", works now" : ""}`}</bdi>
          </small>
        )}
        {gave.slice(0, 2).map(({ key }) => {
          const { href, onOpen: onGo } = link(pageAddress(key));
          return (
            <a key={key} className="came" href={href} onClick={onGo} title="What came out of it">
              <Sign name="doc" />
              <bdi>{called(key)}</bdi>
            </a>
          );
        })}
        <Label tone={stands.tone}>{is === "waits" ? "Waits" : stands.words}</Label>
      </span>
    </li>
  );
}

/** One of them gave work to another. It says why, as a comment does. */
const HandedOver = ({ one: { by, to, why, at, what } }: { one: Handed & { what: string } }) => (
  <p className="handed">
    <b>
      <bdi>{nameOf(by)}</bdi>
    </b>{" "}
    <bdi>{`gave “${what}” to ${nameOf(to)}. ${sentence(why)}`}</bdi>{" "}
    <time className="soft" dateTime={at} title={wholeTime(Date.parse(at))}>
      {ago(Date.parse(at), Date.now())}
    </time>
  </p>
);
