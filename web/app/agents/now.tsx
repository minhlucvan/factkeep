import type { ReactNode } from "react";

import type { AtWork, PageSteps, PageStepsRead, RunLine, RunList, TaskLine, TaskStory } from "../../client/shapes.ts";
import { Tile, type Look } from "../../design/tile.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { GOING_ON, keptSteps, stepsWith, taskOf } from "../questions.ts";
import { followed } from "../starting.tsx";
import { useAnswer, useGoing, useSpace, useWatching } from "../using.tsx";
import { ago, plainTitle } from "../words.ts";
import { worksFor } from "./turn.ts";

const WORK: Look = { sign: "list", tone: "blue" };

/** One that was let go can still hold a task, and then nobody else does it. */
export function Now({ agent, works, isOut, isQuiet, next }: { agent: string; works: AtWork["agents"][number] | undefined; isOut: boolean; isQuiet: boolean; next: readonly TaskLine[] }) {
  const { answers } = useSpace();
  const { value } = useAnswer<RunList>(GOING_ON);
  const runs = value?.runs ?? [];
  const pages = [...new Set(runs.flatMap((one) => followed(one) ?? []))];
  const stepsNow = (id: string) => answers.read(stepsWith(id)).answer?.value as PageSteps | undefined;
  // Work whose page has newer steps by now goes on with those that it began with.
  const before = ({ key, version }: RunLine["playbook"]) => keptSteps(key, version);
  const older = runs.filter((one) => {
    const page = followed(one);
    const now = page === undefined ? undefined : stepsNow(page);
    return now !== undefined && now.approved?.version !== one.playbook.version;
  });
  useWatching([...new Set([...pages.map(stepsWith), ...older.map(({ playbook }) => before(playbook))])]);
  const keptBy = (playbook: RunLine["playbook"]) => (answers.read(before(playbook)).answer?.value as { value: { _steps?: PageStepsRead } } | undefined)?.value._steps;
  const turns = worksFor(agent, runs, stepsNow, keptBy);
  const tasks = [...(works?.works ?? [])];
  // The task of a step is the same work once more.
  for (const { isOwn, doing } of turns) {
    const at = isOwn ? tasks.findIndex(({ title }) => title === doing) : -1;
    if (at >= 0) tasks.splice(at, 1);
  }
  if (!tasks.length && !turns.length && !next.length) return null;
  const further = works ? works.works_total - works.works.length : 0;
  return (
    <Part name={isOut ? "Still holds" : "Now"}>
      {turns.map(({ run, name, to, says, at }) => (
        <Row key={run} look={WORK} name={name} to={to} says={says} beside={at} />
      ))}
      {tasks.map(({ task, title }) => (
        <TaskRow key={task} task={task} title={title} stands={isQuiet || isOut ? "not finished" : "now"} />
      ))}
      {next.map(({ key, title }) => (
        <Row key={key} look={LOOKS.tasks} name={plainTitle(title)} to={taskAddress(key)} beside="next" />
      ))}
      {further > 0 && <p className="soft">{`And ${further} more.`}</p>}
    </Part>
  );
}

/** Work of one step, and of a second one if a person has to say yes to it. */
function TaskRow({ task, title, stands }: { task: string; title: string; stands: string }) {
  const { value } = useAnswer<TaskStory>(taskOf(task));
  return <Row look={LOOKS.tasks} name={plainTitle(title)} to={taskAddress(task)} beside={value?.task.needs_yes ? `${stands}, step 1 of 2` : stands} />;
}

/** One of several things in a part. All of it can be pressed. */
export function Row({ look, name, to, says, at, beside }: { look: Look; name: string; to: string; says?: string; at?: string; beside?: string }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a className="ln" href={href} onClick={onOpen}>
      <Tile look={look} />
      <b>
        <bdi>{name}</bdi>
      </b>
      <span className="x">{says}</span>
      {at && <When at={at} />}
      {beside && <span className="soft r">{beside}</span>}
    </a>
  );
}

const When = ({ at, place }: { at: string; place?: string }) => (
  <span className="soft r">
    <time dateTime={at}>{`${place ? `${place}, ` : ""}${ago(Date.parse(at), Date.now())}`}</time>
  </span>
);

export function Part({ name, children }: { name: string; children: ReactNode }) {
  return (
    <section aria-label={name}>
      <h2>{name}</h2>
      <div className="its-rows">{children}</div>
    </section>
  );
}

