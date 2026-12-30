import type { Tasks, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Line } from "../../design/line.tsx";
import { Waiting } from "../frame/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { useAll, useParts } from "../parts.ts";
import type { One } from "../people/index.tsx";
import { taskOf, tasksOf } from "../questions.ts";
import { Written } from "../tasks/index.tsx";
import { useGoing, useSpace } from "../using.tsx";
import { ago, wholeTime } from "../words.ts";
import { sorted } from "./next.ts";
import { rowOf, type TaskRow } from "./rows.ts";

export type ItsLines = ReturnType<typeof useTasks>;

/** The tasks that were given to it, and those that it took. */
export function useTasks(agent: string, works: One["works"]) {
  const { parts, why, more, isAsking } = useParts<Tasks>((next) => tasksOf({ for: agent }, next));
  const listed = parts?.flatMap(({ lines }) => lines) ?? [];
  const known = new Set(listed.map(({ key }) => key));
  const taken = (works?.works ?? []).map(({ task }) => task).filter((task) => !known.has(task));
  const { values } = useAll<TaskStory>(taken.map(taskOf));
  const lines = [...new Map([...values.map(({ line }) => line), ...listed].map((line) => [line.key, line])).values()];
  return { lines: parts && lines, why, more, isAsking };
}

/** The same tasks as on the page of all tasks: those that are open, and those that are over. */
export function ItsTasks({ agent, tasks: { lines, why, more, isAsking } }: { agent: string; tasks: ItsLines }) {
  const { me } = useSpace();
  if (!lines) return <Waiting why={why} />;
  const { open, done } = sorted(lines);
  return (
    <>
      {!lines.length && <p className="soft">Nothing here.</p>}
      {[{ name: "Open", some: open }, { name: "Done", some: done }].map(
        ({ name, some }) =>
          some.length > 0 && (
            <section key={name} aria-label={name}>
              <h2>{name}</h2>
              <ul className="lst">
                {some.map((one) => (
                  <TaskRowLine key={one.key} row={rowOf(one, me.name, agent)} />
                ))}
              </ul>
            </section>
          ),
      )}
      {more && (
        <Button kind="quiet" disabled={isAsking} onClick={more}>
          Show more
        </Button>
      )}
    </>
  );
}

/** One task in the list. */
function TaskRowLine({ row }: { row: TaskRow }) {
  const { link } = useGoing();
  const at = Date.parse(row.at);
  return (
    <Line
      look={LOOKS.tasks}
      name={<Written words={row.name} />}
      {...link(taskAddress(row.id))}
      beside={
        <>
          <Label tone={row.label.tone}>{row.label.words}</Label>
          {row.says.map((words) => (
            <bdi key={words} className="soft">
              {words}
            </bdi>
          ))}
          <time className="soft" dateTime={row.at} title={wholeTime(at)}>
            {ago(at, Date.now())}
          </time>
        </>
      }
      says={
        row.asks && (
          <span className="w">
            <bdi>{row.asks}</bdi>
          </span>
        )
      }
    />
  );
}
