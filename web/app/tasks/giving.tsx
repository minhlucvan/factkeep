import { useRef, useState } from "react";

import type { Assigned, NewTask, Task } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { Sign } from "../../design/signs.tsx";
import { taskAddress } from "../journal/index.tsx";
import { useNewWork } from "../new-work.ts";
import { AT_WORK, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { again } from "../task-asked.ts";

/** So long a title may be. */
const MOST = 200;

/** The button for new work. */
export function NewWork({ page = null, isQuiet = false }: { page?: string | null; isQuiet?: boolean }) {
  const { me } = useSpace();
  const begin = useNewWork();
  if (me.role === "read") return null;
  return (
    <Button kind={isQuiet ? "quiet" : "main"} onClick={() => begin({ page })}>
      <Sign name="plus" />
      New task
    </Button>
  );
}

/** The same work once more, perhaps in other words. */
export function OnceMore({ task }: { task: Task }) {
  const space = useSpace();
  const { say } = useTelling();
  const { go } = useGoing();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  const ask = async (task: NewTask) => {
    try {
      const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: [task] }, [AT_WORK, TODAY]);
      say({ says: "The task is made." });
      go(taskAddress(made.tasks[0] ?? ""));
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
  return (
    <>
      <Button ref={button} kind="quiet" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Ask for it again
      </Button>
      <OneLine name="What should be done?" hint="One line" most={MOST} before={task.title} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} onSend={(words) => ask(again(task, words))} />
    </>
  );
}
