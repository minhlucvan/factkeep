import { useState } from "react";

import type { TaskLine, TaskPlan, TaskStory } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { pageAddress } from "../journal/index.tsx";
import { useTalk } from "../page/index.tsx";
import { taskOf } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { askedIn, nameOf } from "../words.ts";
import { TaskItem } from "./item.tsx";
import { useTaskActs } from "./moving.ts";
import { useNames } from "./names.ts";
import { dayName, doerName, doerOf, isHeld, whereIs } from "./people.ts";
import type { Said } from "./says.ts";
import { TaskWindow } from "./window.tsx";
import { Written } from "./words.tsx";

/** Whether the server tells of a plan for this task, also that there is none yet. One of before does not. */
export const isJob = ({ plan }: TaskStory): boolean => plan !== undefined;

const doneOf = (all: readonly TaskLine[]): number => all.filter((line) => whereIs(line) === "done").length;

/** What happens with it now. What needs a person comes first. `decides` says whether that can be this one. */
export function jobSays({ line, plan, from_plan: tasks = [] }: TaskStory, decides: boolean): Said {
  const now = whereIs(line);
  const who = line.for ? nameOf(line.for) : "Somebody";
  if (now === "done") return { words: "Done", tone: "green" };
  if (now === "dropped") return { words: "Dropped", tone: "grey" };
  if (askedIn(line) !== undefined) return { words: `${who} asks something`, tone: "yellow" };
  if (plan?.waits) return { words: `${plan.approved ? "A new version of the plan" : "The plan"} waits for ${decides ? "you" : "a yes"}`, tone: "yellow" };
  const waits = tasks.filter((one) => whereIs(one) === "waits").length;
  if (waits) return { words: waits === 1 ? "One task waits for a person" : `${waits} tasks wait for a person`, tone: "yellow" };
  if (plan?.approved && tasks.length) return { words: `The work goes on, ${doneOf(tasks)} of ${tasks.length} done`, tone: "blue" };
  return isHeld(line) ? { words: `${who} works on it`, tone: "blue" } : { words: `${who} begins with it soon`, tone: "grey" };
}

/** The whole job on one page: what is wanted, when it is done, its plan, and how far each task from the plan is. */
export function Job({ story }: { story: TaskStory }) {
  const { me } = useSpace();
  const { line, task, plan, done_when: checks = [], from_plan: tasks = [] } = story;
  const decides = me.role === "approve" || me.role === "manage";
  const status = jobSays(story, decides);
  const facts: Property[] = [
    { id: "status", name: "Status", sign: "choice", value: <Label tone={status.tone}>{status.words}</Label> },
    { id: "for", name: "For", sign: "agent", value: <bdi>{task.for ? nameOf(task.for) : "Anyone"}</bdi> },
    { id: "by", name: "Asked by", sign: "person", value: <bdi>{nameOf(task.asked_by)}</bdi> },
    ...(line.until ? [{ id: "until", name: "Until", sign: "calendar" as const, value: dayName(line.until) }] : []),
  ];
  return (
    <div className="job">
      <Properties all={facts} />
      <h2>What we want</h2>
      <p className="task-text">
        <Written words={task.goal} />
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
          <PlanRow plan={plan} decides={decides} />
        </>
      )}
      {tasks.length > 0 && <FromPlan name={line.key} tasks={tasks} />}
      {line.own_page && <TalkOf page={line.own_page} />}
    </div>
  );
}

function PlanRow({ plan: { page, by, waits, approved }, decides }: { plan: TaskPlan; decides: boolean }) {
  const { href, onOpen } = useGoing().link(pageAddress(page.key));
  const says = waits || !approved ? `${nameOf(by)} wrote it${waits ? `, and it waits for ${decides ? "your yes" : "the yes of a person"}` : ""}` : `${approved.by ? nameOf(approved.by) : "A person"} approved version ${approved.version}`;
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

function FromPlan({ name, tasks }: { name: string; tasks: readonly TaskLine[] }) {
  const { me } = useSpace();
  const acts = useTaskActs([taskOf(name)]);
  const called = useNames(tasks.flatMap(({ page, made = [] }) => [...(page ? [page] : []), ...made.map(({ key }) => key)]));
  const [open, setOpen] = useState<string>();
  return (
    <>
      <div className="job-head">
        <h2>Tasks from the plan</h2>
        <span className="soft">{`${doneOf(tasks)} of ${tasks.length} done`}</span>
      </div>
      <ul className="tls" aria-label="Tasks from the plan">
        {tasks.map((line) => (
          <TaskItem key={line.key} line={line} called={called} acts={acts} onOpen={({ key }) => setOpen(key)} says={doerName(doerOf(line), me.name)} />
        ))}
      </ul>
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
    </>
  );
}

/** What people and agents say about the task. It hangs on the page that the task was opened as. */
function TalkOf({ page }: { page: string }) {
  const { part } = useTalk(true);
  return (
    <>
      <h2>Comments</h2>
      {part && <part.AllTalk page={page} />}
    </>
  );
}
