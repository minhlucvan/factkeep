import { Fragment, useState, type ReactNode } from "react";

import { jobOf, type JobShown } from "../../client/jobs.ts";
import type { Called, PageAt, RunStory, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { calledOf, runOf, taskOf } from "../questions.ts";
import { toPage } from "../heights.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { ago, askedIn, many, missesIn, nameOf, placeName, plainTitle, runWith, wayName, whyOf, wholeTime } from "../words.ts";
import { Chain } from "./chain-picture.tsx";
import { OnceMore } from "./giving.tsx";
import { isJob, Job } from "./job.tsx";
import { useTaskActs } from "./moving.ts";
import { doerOf, movesOf } from "./people.ts";
import { boxesOf, droppedIn, happened, holderOf, labelOf, textOf, until, whereTo, type Happened } from "../task-says.ts";
import { Written } from "./words.tsx";
import "./tasks.css";

const WAY = [{ name: "Tasks", to: "/tasks" }];

/** One task: how far it is, what it made and what happened, and below that what someone wanted. */
export function OneTask({ name }: { name: string }) {
  const { value, why } = useAnswer<TaskStory>(taskOf(name));
  const { me } = useSpace();
  if (!value) {
    return (
      <Page look={LOOKS.tasks} title="Task" way={WAY}>
        <Waiting why={why} />
      </Page>
    );
  }
  const { task, line } = value;
  const text = textOf(task);
  const decides = me.role === "approve" || me.role === "manage";
  return (
    <Page look={LOOKS.tasks} title={plainTitle(task.title)} heading={<h1><Written words={task.title} /></h1>} way={WAY}>
      <div className="task">
        {isJob(value) ? <JobOf story={value} decides={decides} /> : <><Work story={value} decides={decides} /><About story={value} /></>}
        {!isJob(value) && text && (
          <section aria-label="What to do" className="task-text">
            <Written words={text} />
          </section>
        )}
        {decides && line.stage !== "waiting" && <Later story={value} />}
        <details className="soft small task-name">
          <summary>Its name for an agent</summary>
          <bdi>{line.key}</bdi>
        </details>
      </div>
    </Page>
  );
}

/** A job with a plan. What an agent asks about it stands first, because the work waits for that. */
function JobOf({ story, decides }: { story: TaskStory; decides: boolean }) {
  const { value: job, why } = useAnswer<JobShown>(jobOf(story.line.key));
  const isAsked = askedIn(story.line) !== undefined;
  return (
    <>
      {isAsked && <Stands story={story} />}
      {isAsked && decides && <Answer story={story} />}
      {job ? <Job job={job} line={story.line} /> : <Waiting why={why} />}
      <Made story={story} />
      <Happenings story={story} isFolded />
    </>
  );
}

/** The card: the steps, how it stands, what it made, and what happened. */
function Work({ story, decides }: { story: TaskStory; decides: boolean }) {
  const { line, above, below, beside } = story;
  const tasks = 1 + above.length + below.length + beside.length;
  return (
    <section className="work" aria-label="The work">
      <p className="soft">{tasks > 1 ? `${tasks.toLocaleString("en-GB")} pieces of work` : "One piece of work"}</p>
      {tasks > 1 ? <Chain story={story} /> : <Boxes story={story} />}
      <Stands story={story} />
      {decides && askedIn(line) !== undefined && <Answer story={story} />}
      <Made story={story} />
      <Happenings story={story} />
    </section>
  );
}

function Boxes({ story }: { story: TaskStory }) {
  return (
    <ol className="boxes">
      {boxesOf(story).map(({ id, name, who, state }) => (
        <li key={id} className={state} aria-current={state === "now" ? "step" : undefined}>
          <b>
            {state === "done" && <Sign name="tick" />}
            <bdi>{name}</bdi>
            {state === "done" && <span className="unseen">, done</span>}
          </b>
          <span>{who}</span>
        </li>
      ))}
    </ol>
  );
}

const Time = ({ at }: { at: string }) => (
  <time dateTime={at} title={wholeTime(Date.parse(at))}>
    {ago(Date.parse(at), Date.now())}
  </time>
);

/** Several links in one sentence. */
const Several = ({ all }: { all: ReactNode[] }) => all.map((one, at) => <Fragment key={at}>{at > 0 && ", "}{one}</Fragment>);

function Way({ to, children }: { to: string; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} onClick={onOpen}>
      {children}
    </a>
  );
}

/** The exact version. What stands there today can be another one. */
const exactly = ({ key, version }: { key: string; version?: number | null }): string => `/w/${key}${version ? `?v=${version}` : ""}`;

function useCalled(keys: readonly string[]): (key: string) => string {
  const { value } = useAnswer<Called>(calledOf(keys));
  return (key) => value?.names[key] ?? placeName(key);
}

/** One sentence: what it waits for, or who works on it. */
export function Stands({ story: { line, task, steps, above, below, beside } }: { story: TaskStory }) {
  const { me } = useSpace();
  const called = useCalled((line.decide ?? []).map(({ key }) => key));
  const isMine = doerOf(line) === me.name;
  const done = isMine && movesOf(line, me).includes("done") && <Done line={line} />;
  const [holder, asks, dropped] = [holderOf(line), askedIn(line), droppedIn(line)];
  const undecided = line.decide?.length ? (
    <p>
      It waits for a yes: <Several all={line.decide.map((one) => <Way key={one.key} to={exactly(one)}><bdi>{called(one.key)}</bdi></Way>)} />
    </p>
  ) : null;
  if (holder && isMine && done) {
    return (
      <>
        <p>You work on it.</p>
        {done}
      </>
    );
  }
  if (holder) {
    return (
      <p className="running">
        <span>
          <b>{nameOf(holder.by)}</b> works on it, until <time dateTime={holder.until}>{until(Date.parse(holder.until), Date.now())}</time>
        </span>
      </p>
    );
  }
  const misses = missesIn(line);
  if (misses !== undefined) return <p>{misses}</p>;
  if (asks !== undefined) {
    const last = steps.at(-1);
    const by = last && askedIn(last) !== undefined ? last.by.agent : undefined;
    return (
      <div className="yellow" role="note" aria-label="A question">
        <p>
          <b>{by ? `${nameOf(by)} asks: ` : "It waits for a person: "}</b>
          <Written words={asks} />
        </p>
      </div>
    );
  }
  if (dropped !== undefined) {
    return (
      <p>
        <b>It was dropped: </b>
        <Written words={dropped} />
      </p>
    );
  }
  if (line.state === "done") {
    return (
      <>
        {line.missing?.length ? <p>It ended without <Several all={line.missing.map((key) => <bdi key={key}>{key}</bdi>)} />.</p> : undecided ? null : <p>All steps are done.</p>}
        {undecided}
      </>
    );
  }
  if (undecided) return undecided;
  if (line.blocked_by?.length) {
    const titles = new Map([...above, ...below, ...beside].map((one) => [one.key, one.title]));
    return (
      <p>
        It begins after <Several all={line.blocked_by.map((key) => <Way key={key} to={taskAddress(key)}><bdi>{plainTitle(titles.get(key) ?? key)}</bdi></Way>)} />.
      </p>
    );
  }
  if (isMine) {
    return (
      <>
        <p>This task is yours.</p>
        {done}
      </>
    );
  }
  return <p className="soft">{task.for ? `It waits until ${nameOf(task.for)} takes it.` : "Any agent can take it."}</p>;
}

/** Ends it like a tick in the list. The line that says so has the way back. */
function Done({ line }: { line: TaskStory["line"] }) {
  const acts = useTaskActs();
  return (
    <div className="answer">
      <div>
        <Button kind="main" onClick={() => void acts.move(line, "done")}>
          Done
        </Button>
      </div>
    </div>
  );
}

/** What the last act of this person did not reach, because someone was faster, is shown at once. */
function useAct(story: TaskStory) {
  const space = useSpace();
  const { tell, say } = useTelling();
  const [isSending, setSending] = useState(false);
  const question = taskOf(story.line.key);
  const act = async (words: string, isDropped: boolean, onDone: () => void) => {
    if (!words.trim()) return tell(isDropped ? "Say why, so that others know." : "An answer needs words.");
    setSending(true);
    try {
      await space.act("/v1/do/task.answer", { task: story.line.key, saw: story.line.version, text: words, drop: isDropped }, [question]);
      onDone();
      say({ says: isDropped ? "The task is dropped." : "The task is open again." });
      // The box goes away, and the keyboard would go with it.
      toPage();
    } catch (error) {
      tell(whyOf(error));
      space.answers.again(question);
    }
    setSending(false);
  };
  return { act, isSending };
}

function Answer({ story }: { story: TaskStory }) {
  const [words, type] = useWords(story.line.key, "answer");
  const { act, isSending } = useAct(story);
  const send = (isDropped: boolean) => void act(words, isDropped, () => type(""));
  return (
    <div className="answer">
      <Box label="Your answer" hint="Answer in your own words" words={words} type={type} />
      <div>
        <Button kind="main" disabled={isSending} onClick={() => send(false)}>
          Answer
        </Button>
        <Button kind="quiet" disabled={isSending} onClick={() => send(true)}>
          Drop the task
        </Button>
      </div>
    </div>
  );
}

/** It grows with what stands in it. */
export function Box({ label, hint, words, type, ...own }: { label: string; hint: string; words: string; type: (words: string) => void } & Omit<React.ComponentProps<"textarea">, "className" | "style" | "value" | "onChange">) {
  // The caret says enough to whoever writes. Whoever comes with Tab looks for a mark, as on each button.
  const [isReached, setReached] = useState(false);
  return (
    <div className="grows" data-words={`${words || hint}\n`}>
      <textarea {...own} data-reached={isReached || undefined} onKeyUp={(event) => event.key === "Tab" && setReached(true)} onBlur={() => setReached(false)} rows={1} aria-label={label} placeholder={hint} value={words} onChange={(event) => type(event.target.value)} />
    </div>
  );
}

/** What one does with a task that asks nothing. */
function Later({ story }: { story: TaskStory }) {
  const { stage, key } = story.line;
  const [words, type] = useWords(key, "answer");
  const [isOpen, setOpen] = useState(words !== "");
  const { act, isSending } = useAct(story);
  if (stage === "done" || stage === "dropped") {
    return (
      <p className="task-end">
        <OnceMore task={story.task} />
      </p>
    );
  }
  return (
    <div className="task-end">
      <Button kind="quiet" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>
        Drop this task
      </Button>
      {isOpen && (
        <div className="answer">
          <Box label="Why it is dropped" hint="Say why, so that others know" words={words} type={type} autoFocus />
          <div>
            <Button disabled={isSending} onClick={() => void act(words, true, () => type(""))}>
              Drop the task
            </Button>
          </div>
        </div>
      )}
    </div>
  );
}

/** The pages that it made, each at the version that it gave. */
function Made({ story: { task, steps, line } }: { story: TaskStory }) {
  const { outputs = [], drafts = [] } = task;
  const called = useCalled(outputs.map(({ key }) => key));
  const run = drafts.some(({ stays }) => stays) ? runWith(line.key) : undefined;
  const { value: work } = useAnswer<RunStory>(run === undefined ? null : runOf(run));
  if (!outputs.length) return null;
  const maker = steps.findLast(({ state, by }) => state === "done" && by.agent)?.by.agent;
  const about = ({ key }: PageAt): ReactNode => {
    const draft = drafts.find((one) => one.key === key);
    if (!draft) return maker && <span className="soft">{nameOf(maker)}</span>;
    const { stands } = draft;
    return stands ? <Way to={pageAddress(stands.key)}>{`In ${wayName(stands.key)}`}</Way> : <span className="soft">{whereTo(draft, work?.stopped !== undefined)}</span>;
  };
  return (
    <section aria-label="What it made" className="made">
      <h2>What it made</h2>
      <ul>
        {outputs.map((one) => (
          <li key={one.key}>
            <Tile look={lookOf(drafts.find(({ key }) => key === one.key)?.place ?? one.key, {})} />
            <Way to={exactly(one)}>
              <bdi>{called(one.key)}</bdi>
            </Way>
            {about(one)}
          </li>
        ))}
      </ul>
    </section>
  );
}

function Happenings({ story: { steps }, isFolded = false }: { story: TaskStory; isFolded?: boolean }) {
  const { me } = useSpace();
  return (
    <details open={!isFolded} className="happened">
      <summary>What happened</summary>
      <ol aria-label="What happened">
        {happened(steps, me.name).map((one) => (
          <Happening key={one.id} one={one} />
        ))}
      </ol>
    </details>
  );
}

function Happening({ one: { who, did, words, at, window } }: { one: Happened }) {
  return (
    <li>
      <b title={window ? `In the window ${window}` : undefined}>{who}</b> {did}{" "}
      <span className="soft">
        <Time at={at} />
      </span>
      {words && (
        <p>
          <Written words={words} />
        </p>
      )}
    </li>
  );
}

/** Its properties. What is not there has no row. */
function About({ story: { task, line, steps } }: { story: TaskStory }) {
  const { inputs = [], applies = [], locks = [] } = task;
  const called = useCalled([...inputs, ...applies].map(({ key }) => key));
  const holder = holderOf(line);
  const { words, tone } = labelOf(line);
  const pages = (all: ReactNode[]) => (
    <ul>
      {all.map((one, at) => (
        <li key={at}>{one}</li>
      ))}
    </ul>
  );
  const page = (one: { key: string; version?: number | null }) => (
    <Way to={exactly(one)}>
      <bdi>{called(one.key)}</bdi>
    </Way>
  );
  const wasClaimed = steps.some((step) => holderOf(step));
  const all: (Property | false | undefined)[] = [
    { id: "status", name: "Status", sign: "choice", value: <Label tone={tone}>{words}</Label> },
    { id: "for", name: "Given to", sign: "agent", value: task.for ? <Way to={`/agents/${nameOf(task.for)}`}><bdi>{nameOf(task.for)}</bdi></Way> : "Anyone" },
    holder && { id: "claimed", name: "In work", sign: "work", value: <span title={`In the window ${holder.instance}`}><bdi>{nameOf(holder.by)}</bdi>{holder.agent && <span className="soft">, with version {holder.agent.version} of its handbook</span>}</span> },
    { id: "by", name: "Started by", sign: "person", value: <><bdi>{nameOf(task.asked_by)}</bdi> <span className="soft"><Time at={task.asked_at} /></span></> },
    task.needs_yes === true && { id: "yes", name: "Needs your yes", sign: "tick", value: <input type="checkbox" className="tick" aria-label="Needs your yes" checked disabled /> },
    Boolean(task.scope) && { id: "scope", name: "May write in", sign: "folder", value: <Way to={`/tasks?${new URLSearchParams({ scope: task.scope ?? "" })}`}><bdi>{wayName(task.scope ?? "")}</bdi></Way> },
    Boolean(task.reason) && { id: "reason", name: "Reason", sign: "text", value: <bdi>{task.reason}</bdi> },
    inputs.length > 0 && { id: "inputs", name: "Reads first", sign: "doc", value: pages(inputs.map((one) => <>{page(one)}{(one.newest || !one.version) && <span className="soft small">{one.version ? " the newest when it was taken" : " the newest when someone takes it"}</span>}</>)) },
    Boolean(task.scope) && { id: "rules", name: "Rules", sign: "book", value: applies.length ? pages(applies.map((one) => <>{page(one)}<span className="soft small">{one.approved ? " approved when it was taken" : " not approved when it was taken"}</span></>)) : <span className="soft">{wasClaimed ? "No page said how work is done there." : "Whoever takes it gets the pages that say how work is done there."}</span> },
    locks.length > 0 && { id: "locks", name: "Locks", sign: "lock", value: <Several all={locks.map((key) => <bdi key={key}>{key}</bdi>)} /> },
    task.tries > 1 && { id: "tries", name: "Taken", sign: "clock", value: `${many(task.tries, "time")} since a person last looked` },
  ];
  return <Properties all={all.filter((one) => Boolean(one)) as Property[]} />;
}
