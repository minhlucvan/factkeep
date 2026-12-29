import { useState } from "react";

import type { JobShown, JobTask, PlanQuestion, PlanShown, TaskLine, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { useTalk } from "../page/index.tsx";
import { jobOf, taskOf, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { askedIn, nameOf, whyOf } from "../words.ts";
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
export function jobSays({ is, for: agent, plan, tasks }: JobShown, line: TaskLine): Said {
  const who = agent ? nameOf(agent) : "An agent";
  if (is === "done") return { words: "Done", tone: "green" };
  if (is === "dropped") return { words: "Dropped", tone: "grey" };
  if (askedIn(line) !== undefined) return { words: `${who} asks something`, tone: "yellow" };
  if (is === "plan_waits") return { words: `${plan?.approved ? "A new version of the plan" : "The plan"} waits for ${plan?.may_start ? "you" : "a yes"}`, tone: "yellow" };
  const waits = tasks.filter((one) => one.is === "waits").length;
  if (waits) return { words: waits === 1 ? "One task waits for a person" : `${waits} tasks wait for a person`, tone: "yellow" };
  if (is === "works") return { words: `The work goes on, ${doneOf(tasks)} of ${tasks.length} done`, tone: "blue" };
  if (is === "last_look") return { words: `All tasks are over. ${who} sums it up`, tone: "blue" };
  return is === "plans" ? { words: `${who} writes the plan`, tone: "blue" } : { words: `${who} begins with it soon`, tone: "grey" };
}

/** The whole job on one page: what is wanted, when it is done, its plan, and how far each task from the plan is. */
export function Job({ job, line }: { job: JobShown; line: TaskLine }) {
  const { me } = useSpace();
  const { plan, tasks, done_when: checks, page } = job;
  const status = jobSays(job, line);
  const facts: Property[] = [
    { id: "status", name: "Status", sign: "choice", value: <Label tone={status.tone}>{status.words}</Label> },
    // Who does what stands with each task, and nobody has to care.
    { id: "for", name: "For", sign: "agent", value: <bdi>{job.for ? nameOf(job.for) : "The team"}</bdi> },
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
          {plan.questions.length > 0 && <Questions name={job.task} plan={plan} mayAnswer={me.role === "approve" || me.role === "manage"} />}
        </>
      )}
      {tasks.length > 0 && <FromPlan name={job.task} tasks={tasks} />}
      {page && <TalkOf page={page.key} />}
    </div>
  );
}

function PlanRow({ plan: { page, by, approved, may_start: mayStart }, waits }: { plan: PlanShown; waits: boolean }) {
  const { href, onOpen } = useGoing().link(pageAddress(page.key));
  const says = waits ? `${nameOf(by)} wrote it, and it waits for ${mayStart ? "your yes" : "the yes of a person"}` : approved ? `${nameOf(approved.by)} approved version ${approved.page.version}` : `${nameOf(by)} wrote it`;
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

/** What whoever wrote the plan has to know. Only the steps that need an answer wait for it. */
function Questions({ name, plan, mayAnswer }: { name: string; plan: PlanShown; mayAnswer: boolean }) {
  return (
    <>
      <h2>{nameOf(plan.by)} needs to know</h2>
      <ol className="needs-to-know">
        {plan.questions.map((one) => (
          <li key={one.text}>
            <Written words={one.text} />
            {one.answer ? (
              <p>
                <b>{one.answer.answer}</b> <span className="soft">{nameOf(one.answer.by)}</span>
              </p>
            ) : (
              mayAnswer && <AnswerTo name={name} question={one} />
            )}
          </li>
        ))}
      </ol>
    </>
  );
}

function AnswerTo({ name, question: { text, choices = [] } }: { name: string; question: PlanQuestion }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [words, setWords] = useWords(name, `answer to ${text}`);
  const [isSending, setSending] = useState(false);
  const send = async (answer: string) => {
    if (isSending) return;
    if (!answer.trim()) return tell("Write your answer first.");
    setSending(true);
    try {
      await space.act("/v1/do/plan.answer", { task: name, question: text, answer: answer.trim() }, [jobOf(name), taskOf(name), TODAY]);
      setWords("");
      say({ says: "You answered it." });
    } catch (error) {
      tell(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <form
      className="answer-to"
      onSubmit={(event) => {
        event.preventDefault();
        void send(words);
      }}
    >
      {choices.map((one) => (
        <Button key={one} disabled={isSending} onClick={() => void send(one)}>
          {one}
        </Button>
      ))}
      <input aria-label={`Another answer: ${text}`} placeholder={choices.length ? "Another answer" : "Your answer"} value={words} onChange={({ target }) => setWords(target.value)} />
      {words.trim() !== "" && (
        <Button kind="main" isSubmit disabled={isSending}>
          Answer
        </Button>
      )}
    </form>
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
          <OneStep key={one.task} one={one} called={called} onOpen={() => setOpen(one.task)} />
        ))}
      </ul>
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
    </>
  );
}

/** One task from the plan: what it is, quietly who does it, why it waits, what came out of it and how far it is. */
function OneStep({ one: { task, title, who, is, why, gave }, called, onOpen }: { one: JobTask; called: (key: string) => string; onOpen: () => void }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const way = link(taskAddress(task));
  const stands = STANDS[is];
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
        {who && (
          <small>
            <bdi>{doerName(who, me.name)}</bdi>
          </small>
        )}
      </div>
      <span className="tr">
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

/** What people and agents say about the job. It hangs on its page. */
function TalkOf({ page }: { page: string }) {
  const { part } = useTalk(true);
  return (
    <>
      <h2>Comments</h2>
      {part && <part.AllTalk page={page} />}
    </>
  );
}
