import { useState, type ReactNode } from "react";

import type { Tasks } from "../../client/shapes.ts";
import { Tabs } from "../../design/tabs.tsx";
import { Waiting } from "../frame/index.tsx";
import { tasksOf } from "../questions.ts";
import { useParts } from "../parts.ts";
import { useAnswer } from "../using.tsx";
import { NewWork } from "./giving.tsx";
import { TaskItem } from "./item.tsx";
import { useTaskActs } from "./moving.ts";
import { useNames } from "./names.ts";
import { whereIs } from "./people.ts";
import { Board, More } from "./tasks.tsx";
import { TaskWindow } from "./window.tsx";
import "./tasks.css";

const VIEWS = [
  { id: "list", name: "List", sign: "list" },
  { id: "board", name: "Board", sign: "board" },
] as const;
type View = (typeof VIEWS)[number]["id"];

/** The tasks of one page and of all below it, as they stand in its text. `name` is what people call the part. */
export function TasksHere({ page, name, starts }: { page: string; name: string; starts: string | null }) {
  const [view, setView] = useState<View>(starts === "Board" ? "board" : "list");
  return (
    <>
      <Tabs name={`Views of ${name}`} all={VIEWS} at={view} onChoose={setView}>
        <NewWork page={page} isQuiet />
      </Tabs>
      <List page={page} view={view} />
    </>
  );
}

function List({ page, view }: { page: string; view: View }): ReactNode {
  const asked = { page };
  const { parts, why, more, isAsking } = useParts<Tasks>((next) => tasksOf(asked, next));
  const waits = tasksOf({ ...asked, stage: "waiting" });
  const waiting = useAnswer<Tasks>(waits);
  const all = [...new Map([...(waiting.value?.lines ?? []), ...(parts?.flatMap(({ lines }) => lines) ?? [])].map((line) => [line.key, line])).values()];
  const acts = useTaskActs([tasksOf(asked), waits]);
  const called = useNames(all.flatMap(({ page, made = [] }) => [...(page ? [page] : []), ...made.map(({ key }) => key)]));
  const [open, setOpen] = useState<string>();
  if (!parts || (!waiting.value && waiting.why === undefined)) return <Waiting why={why} />;
  const own = { called, acts, onOpen: ({ key }: { key: string }) => setOpen(key) };
  const isOver = (is: string) => is === "done" || is === "dropped";
  const groups = [
    { name: "Open", lines: all.filter((line) => !isOver(whereIs(line))) },
    { name: "Done", lines: all.filter((line) => whereIs(line) === "done") },
  ].filter(({ lines }) => lines.length > 0);
  return (
    <>
      {view === "board" ? (
        <Board all={all} isWhole={!more} {...own} />
      ) : (
        groups.map((group) => (
          <section key={group.name} aria-label={group.name}>
            <h3 className="s">{group.name}</h3>
            <ul className="tls">
              {group.lines.map((line) => (
                <TaskItem key={line.key} line={line} here={page} {...own} />
              ))}
            </ul>
          </section>
        ))
      )}
      {!all.length && <p className="soft">No tasks here yet.</p>}
      {more && <More isAsking={isAsking} onMore={more} />}
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
    </>
  );
}
