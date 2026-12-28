import { useRef, useState } from "react";

import type { Agents, Assigned, NewTask, Task } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { taskAddress } from "../journal/index.tsx";
import { AGENTS, AT_WORK, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import { again, taskFor } from "./asked.ts";

/** So long a title may be. */
const MOST = 200;

/** Makes a task, and goes to its page. */
function useAsking(): (task: NewTask) => Promise<void> {
  const space = useSpace();
  const { say } = useTelling();
  const { go } = useGoing();
  return async (task) => {
    try {
      const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: [task] }, [AT_WORK, TODAY]);
      say({ says: "The task is made." });
      go(taskAddress(made.tasks[0] ?? ""));
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
}

type Given = { agent: string | null; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void };

/** What an agent should do, in one line. */
export function GiveWork({ agent, ...own }: Given) {
  const ask = useAsking();
  const name = agent ? `What should ${nameOf(agent)} do?` : "What should be done?";
  return <OneLine {...own} name={name} hint="One line" most={MOST} onSend={(words) => ask(taskFor(agent, words))} />;
}

/** "New" at the tasks: who does it, and then what. */
export function NewWork() {
  const { value } = useAnswer<Agents>(AGENTS);
  const button = useRef<HTMLButtonElement>(null);
  const [who, setWho] = useState<string>();
  const [isOpen, setOpen] = useState(false);
  // One without a handbook was made by hand, and does tasks. One whose handbook has no yes yet cannot come in.
  const all = value?.agents.filter(({ approved, waits, stands, seat }) => stands !== "out" && (approved === undefined ? waits === undefined : seat.place === "writes"));
  const items = all?.map(({ agent }) => ({ id: agent, name: nameOf(agent), says: "Agent", sign: "agent" as const, isLeading: true }));
  // Without any agent the task still can wait for the first one.
  const other = items ? { id: "", name: "Whoever comes first", sign: "people" as const, isLeading: true } : { id: "", name: "Opening…", isOff: true };
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" className="new" aria-label="New task">
            New
          </button>
        }
        groups={[{ name: "Who does it?", items: items?.length ? items : [other] }]}
        onChoose={(id) => {
          setWho(id);
          setOpen(true);
        }}
      />
      {who !== undefined && <GiveWork key={who} agent={who || null} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} />}
    </>
  );
}

/** The same work once more, perhaps in other words. */
export function OnceMore({ task }: { task: Task }) {
  const ask = useAsking();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <Button ref={button} kind="quiet" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Ask for it again
      </Button>
      <OneLine name="What should be done?" hint="One line" most={MOST} before={task.title} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} onSend={(words) => ask(again(task, words))} />
    </>
  );
}
