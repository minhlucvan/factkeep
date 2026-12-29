import { Label } from "../../design/label.tsx";
import { Line } from "../../design/line.tsx";
import { Board } from "../../design/views.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { STAGES, Written } from "../tasks/index.tsx";
import { useGoing } from "../using.tsx";
import { ago, wholeTime } from "../words.ts";
import type { TaskRow } from "./rows.ts";

/** The same tasks, a column for each state that one of them has. How many there are is said only when all are here. */
export function ByStage({ rows, isWhole }: { rows: readonly TaskRow[]; isWhole: boolean }) {
  const { link } = useGoing();
  const states = [...new Map(rows.map(({ label }) => [label.words, label])).values()];
  const order = [...Object.values(STAGES).map(({ words }) => words as string)];
  const columns = states
    .toSorted((one, two) => order.indexOf(one.words) - order.indexOf(two.words))
    .map(({ words, tone }) => {
      const own = rows.filter(({ label }) => label.words === words);
      const cards = own.map((row) => ({ id: row.id, look: LOOKS.tasks, name: <Written words={row.name} />, says: row.says.join(" · "), ...link(taskAddress(row.id)) }));
      return { name: words, tone, cards, ...(isWhole && { count: own.length }) };
    });
  return columns.length ? <Board name="Tasks" columns={columns} /> : <p className="soft">There are no tasks here.</p>;
}

/** One task in the list. */
export function TaskRowLine({ row }: { row: TaskRow }) {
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
