import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";

import type { Agents } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { Paste } from "../../design/paste.tsx";
import { Sign } from "../../design/signs.tsx";
import { startOf, taskOf } from "../questions.ts";
import { useAnswer, useTelling, useWords } from "../using.tsx";
import { ago, nameOf, whyOf } from "../words.ts";
import { taskAddress } from "../journal/index.tsx";
import { Press } from "./above.tsx";
import { waitsFor, workFrom, type answerers } from "./asked.ts";
import { To } from "./parts.tsx";

/** An agent that was asked and has not answered. */
type Asked = { for: string; stage: string; quiet: boolean };
/** An answer, as its question and the version of it. */
export type Answer = { question: string; version: number; for: string };
/** Does it, says so, and gives whether it worked. */
type Does = (path: string, body: unknown, says: string) => Promise<boolean>;

type WhoOwn = { all: ReturnType<typeof answerers>; chosen: string; name: string; title: string; onChoose: (agent: string) => void };

function Who({ all, chosen, name, title, onChoose }: WhoOwn) {
  const items = all.map(({ agent, job }) => ({ id: agent, name: nameOf(agent), sign: "agent" as const, isChosen: agent === chosen, isLeading: true, ...(job && { says: job }) }));
  return (
    <Menu
      trigger={
        <button type="button" className="who2" aria-label={`${name}: ${nameOf(chosen)}`}>
          <Sign name="agent" />
          {nameOf(chosen)}
        </button>
      }
      groups={[{ name: title, items: items }]}
      onChoose={onChoose}
    />
  );
}

export function TaskName({ task, isFirst }: { task: string; isFirst: boolean }) {
  const { value } = useAnswer<{ task: { title: string } }>(taskOf(task));
  return (
    <>
      {!isFirst && ", "}
      <To to={taskAddress(task)}>{value?.task.title ?? "a task"}</To>
    </>
  );
}

/** What an answer waits for, and how somebody starts the agent if it waits for that. */
export function Waiting({ one, agents }: { one: Asked; agents: Agents }) {
  // An open page does not ask again only because admin was heard. So what counts is how old that was when the answer came.
  const came = useMemo(() => Date.now(), [agents]);
  const waits = waitsFor(one, agents, came);
  const [isOpen, setOpen] = useState(false);
  const { value: start, why } = useAnswer<{ text: string }>(isOpen && waits.is === "start" ? startOf(waits.start) : null);
  const who = nameOf(one.for);
  if (waits.is !== "start") {
    if (waits.is === "read") return <p className="soft wait">{who} reads the page…</p>;
    const says = { dropped: "Nobody answers it any more.", soon: "Nobody has answered yet. It stays here.", "by admin": `Nobody has answered yet. Admin will start ${who}.` };
    return <p className="soft">{says[waits.is]}</p>;
  }
  const starts = nameOf(waits.start);
  return (
    <>
      <p className="soft">
        {waits.heard
          ? `Nobody has answered yet. ${starts} starts ${who}, and was last here ${ago(Date.parse(waits.heard), Date.now())}. If its window is closed, start it again.`
          : `${waits.start === one.for ? `${who} is not here now.` : `${starts} starts ${who}, and is not here now.`} The question stays here.`}
      </p>
      <div className="acts">
        <Press aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>How to start {starts}</Press>
      </div>
      {start && <Paste name={`What starts ${starts}`} text={start.text} />}
      {why !== undefined && <p role="alert">{whyOf(why)}</p>}
    </>
  );
}

/** Someone does what the answer says. The first line is the name of the work. */
export function Give({ one, all, does, onDone }: { one: Answer; all: ReturnType<typeof answerers>; does: Does; onDone: () => void }) {
  const [goal, setGoal] = useWords(one.question, "work");
  const [to, setTo] = useState(one.for);
  const { tell } = useTelling();
  const box = useRef<HTMLTextAreaElement>(null);
  useEffect(() => box.current?.focus(), []);
  const give = async (event: FormEvent) => {
    event.preventDefault();
    const work = workFrom(one, to, goal);
    if (!work) {
      box.current?.focus();
      return tell("Say what to do, so that it is clear when it is done.");
    }
    tell("");
    if (!(await does("/v1/team/make_work", work, `${nameOf(to)} gets the work.`))) return;
    setGoal("");
    onDone();
  };
  return (
    <form onSubmit={(event) => void give(event)}>
      <Who all={all} chosen={to} name="Choose who does it" title="Who should do it?" onChoose={(agent) => { setTo(agent); box.current?.focus(); }} />
      <textarea ref={box} aria-label="What to do" placeholder="What should be done with this answer?" rows={2} maxLength={10000} value={goal} onChange={(event) => setGoal(event.target.value)} />
      <button type="submit" className="line">
        Give it
      </button>
    </form>
  );
}
