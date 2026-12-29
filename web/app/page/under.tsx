import { useEffect, useMemo, useRef, useState, type ComponentProps, type FormEvent } from "react";

import type { Agents, AtWork, Called, Page as PageShown, PageAt, Under as UnderShown } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { Paste } from "../../design/paste.tsx";
import { Sign } from "../../design/signs.tsx";
import { partsOf, Text } from "../folder/index.tsx";
import { AGENTS, AT_WORK, calledOf, folderAddress, pageOf, startOf, taskOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling, useWords } from "../using.tsx";
import { ago, isAgent, many, nameOf, placeName, whyOf } from "../words.ts";
import { taskAddress } from "../journal/index.tsx";
import { joined, offer } from "../asking.ts";
import { PenBox, type Pen } from "../deciding.tsx";
import { Press } from "./above.tsx";
import { answerers, askedAt, mayPut, named, underOf, waitsFor, withoutAt, workFrom } from "./asked.ts";
import { To, When } from "./parts.tsx";

type Question = UnderShown["questions"][number];
/** Does it, says so, and gives whether it worked. */
type Does = (path: string, body: unknown, says: string) => Promise<boolean>;

/** The questions under a page: a person asks an agent, reads its answer, and puts it into the page or makes work of it. */
export function Under({ page, pen, onComment }: { page: PageShown; pen: Pen | undefined; onComment: (() => void) | undefined }) {
  const space = useSpace();
  const { tell, say } = useTelling();
  const { key } = page;
  const { value: under, why } = useAnswer<UnderShown>(underOf(key));
  const { value: agents } = useAnswer<Agents>(AGENTS);
  // Only a person asks, and only who may write.
  const asks = page.writes && !isAgent(space.me.name);
  const { value: atWork, why: noPages } = useAnswer<AtWork>(asks ? AT_WORK : null);
  const pages = [...new Set((under?.questions ?? []).flatMap(({ answer }) => (answer?.rests_on ?? []).map(({ key }) => key)))];
  const { value: called } = useAnswer<Called>(calledOf(pages));
  // Neither a no nor a comment waits for the questions.
  const box = pen && <PenBox pageKey={key} pen={pen} />;
  if (page.trashed || !under || !agents || (asks && !atWork)) return box ? <section id="under" aria-label="Questions about this page"><h2>Questions about this page</h2>{box}</section> : page.trashed ? null : <NoAnswer why={why ?? noPages} />;
  const does: Does = async (path, body, says) => {
    try {
      await space.act(path, body, [underOf(key), pageOf(key)]);
      say({ says });
      return true;
    } catch (error) {
      tell(whyOf(error));
      return false;
    }
  };
  const { questions, total, newest } = under;
  const all = answerers(agents, atWork?.agents ?? []);
  if (!asks && !questions.length && !box) return null;
  return (
    <section id="under" aria-label="Questions about this page">
      <h2>Questions about this page</h2>
      <div className="tk">
        {questions.map((one) => (
          <One key={one.question} one={one} page={page} newest={newest} agents={agents} all={all} names={called?.names ?? {}} asks={asks} does={does} />
        ))}
        {total > questions.length && <p className="soft">{many(total, "question")} stand here, and the newest {questions.length} are shown.</p>}
      </div>
      {box ?? (asks && <Ask page={page} all={all} does={does} onComment={onComment} />)}
    </section>
  );
}

const NoAnswer = ({ why }: { why: unknown }) => (why === undefined ? null : <section id="under" aria-label="Questions about this page"><p role="alert">{whyOf(why)}</p></section>);

/** Stands for whoever answers, if nobody has to. */
const NOBODY = "nobody";

function Ask({ page, all, does, onComment }: { page: PageShown; all: ReturnType<typeof answerers>; does: Does; onComment: (() => void) | undefined }) {
  const [words, setWords] = useWords(page.key, "question");
  const [to, setTo] = useWords(page.key, "who answers");
  const box = useRef<HTMLInputElement>(null);
  const [isListed, setListed] = useState(false);
  /** The `@` that opened the list. */
  const mark = useRef<number>(undefined);
  const { tell } = useTelling();
  const who = all.find(({ agent }) => agent === to) ?? all[0];
  const canAsk = who !== undefined;
  const space = useSpace();
  const { key, title } = page;
  useEffect(() => {
    if (!canAsk) return undefined;
    const take = (more: string) => {
      space.words.type(key, "question", joined(space.words.at(key, "question"), more));
      box.current?.focus();
      box.current?.scrollIntoView({ block: "center" });
    };
    return offer({ title, take });
  }, [canAsk, space, key, title]);
  if (!who)
    return (
      <p className="soft">
        No agent is here yet that could answer. <To to="/people">Bring in an agent</To>
        {onComment && <> or <button type="button" className="more" onClick={onComment}>write a comment</button></>}
      </p>
    );
  const ask = async (event: FormEvent) => {
    event.preventDefault();
    const { to: other, question } = named(words, all);
    if (!question) {
      box.current?.focus();
      return tell("Write your question first.");
    }
    tell("");
    const answers = other ?? who.agent;
    const body = { page: { key: page.key, version: page.version }, for: answers, question };
    if (!(await does("/v1/team/ask_page", body, `${nameOf(answers)} gets your question.`))) return;
    setWords("");
    setTo(answers);
  };
  const choose = (agent: string) => {
    setWords(mark.current === undefined ? words.replace(/@[\w-]*$/, "") : withoutAt(words, mark.current));
    if (agent === NOBODY) return onComment?.();
    setTo(agent);
    box.current?.focus();
  };
  const type = ({ value, selectionStart }: HTMLInputElement) => {
    const at = askedAt(words, value, selectionStart ?? value.length);
    setWords(value);
    if (at === undefined) return;
    mark.current = at;
    setListed(true);
  };
  /** Only the button opens it here. It closes for both. */
  const turn = (isOpen: boolean) => {
    if (isOpen) mark.current = undefined;
    setListed(isOpen);
  };
  return (
    <form onSubmit={(event) => void ask(event)}>
      <Who all={all} chosen={who.agent} name="Choose who answers" title="Who should answer?" isComment={onComment !== undefined} onChoose={choose} isOpen={isListed} onOpen={turn} back={() => (mark.current === undefined ? null : box.current)} />
      <input ref={box} id="ask-here" aria-label="Your question" placeholder="Ask about this page. Write @ to choose who answers" maxLength={10000} value={words} onChange={(event) => type(event.target)} />
      <button type="submit" className="line">
        Ask
      </button>
    </form>
  );
}

type WhoOwn = Pick<ComponentProps<typeof Menu>, "isOpen" | "onOpen" | "back"> & { isComment?: boolean; all: ReturnType<typeof answerers>; chosen: string; name: string; title: string; onChoose: (agent: string) => void };

function Who({ all, chosen, name, title, isComment = false, onChoose, ...opening }: WhoOwn) {
  const items = all.map(({ agent, job }) => ({ id: agent, name: nameOf(agent), sign: "agent" as const, isChosen: agent === chosen, isLeading: true, ...(job && { says: job }) }));
  return (
    <Menu
      trigger={
        <button type="button" className="who2" aria-label={`${name}: ${nameOf(chosen)}`}>
          <Sign name="agent" />
          {nameOf(chosen)}
        </button>
      }
      groups={[{ name: title, items: isComment ? [...items, { id: NOBODY, name: "Nobody", sign: "pen" as const, isLeading: true, says: "A comment for whoever wrote it" }] : items }]}
      onChoose={onChoose}
      {...opening}
    />
  );
}

type OneOwn = { one: Question; page: PageShown; newest: number | null; agents: Agents; all: ReturnType<typeof answerers>; names: Record<string, string>; asks: boolean; does: Does };

function One({ one, page, newest, agents, all, names, asks, does }: OneOwn) {
  const { answer } = one;
  const [isGiven, setGiven] = useState(false);
  const is = { question: one.question, saw: one.version };
  const title = ({ key }: PageAt) => names[key] ?? placeName(key);
  return (
    <div className="t1" id={one.question} role="group" aria-label={`${nameOf(one.asked_by)} asks ${nameOf(one.for)}`} tabIndex={-1}>
      <p>
        <b>{nameOf(one.asked_by)}</b>{" "}
        <span className="soft">
          asks {nameOf(one.for)}, <When at={one.asked_at} />
          {one.about !== newest && (
            <>
              , about <To to={folderAddress(page.key, [["v", String(one.about)]])}>an older version</To>
            </>
          )}
        </span>
      </p>
      <p>{one.text}</p>
      {answer ? (
        <div className="an">
          <p>
            <b>{nameOf(answer.by)}</b>{" "}
            <span className="soft">
              <When at={answer.at} />
            </span>
          </p>
          {one.doc && <Text parts={partsOf(one.doc, "")} links={one.links ?? {}} />}
          {!!answer.rests_on?.length && (
            <p className="soft sr">
              From{" "}
              {answer.rests_on.map((source, at) => (
                <span key={source.key}>
                  {at > 0 && ", "}
                  <To to={folderAddress(source.key, [["v", String(source.version)]])}>{title(source)}</To>
                </span>
              ))}
            </p>
          )}
          {one.kept !== null && <p className="soft">It stands in the page now.</p>}
          {!!one.work?.length && (
            <p className="soft">
              Work that came of it: {one.work.map((task, at) => <TaskName key={task} task={task} isFirst={at === 0} />)}
            </p>
          )}
        </div>
      ) : (
        <Waiting one={one} agents={agents} />
      )}
      {asks && (
        <div className="acts">
          {mayPut(page.frame, one) && <Press onClick={() => void does("/api/page/keep", { key: page.key, page: page.version, ...is }, "The answer stands at the end of the page.")}>Put it in the page</Press>}
          {answer && <Press aria-expanded={isGiven} onClick={() => setGiven(!isGiven)}>Make it work for someone</Press>}
          <button type="button" className="more" onClick={() => void does("/v1/team/close", is, "Folded away. It stays in the history.")}>
            Done
          </button>
        </div>
      )}
      {isGiven && <Give one={one} all={all} does={does} onDone={() => setGiven(false)} />}
    </div>
  );
}

function TaskName({ task, isFirst }: { task: string; isFirst: boolean }) {
  const { value } = useAnswer<{ task: { title: string } }>(taskOf(task));
  return (
    <>
      {!isFirst && ", "}
      <To to={taskAddress(task)}>{value?.task.title ?? "a task"}</To>
    </>
  );
}

function Waiting({ one, agents }: { one: Question; agents: Agents }) {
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
function Give({ one, all, does, onDone }: { one: Question; all: ReturnType<typeof answerers>; does: Does; onDone: () => void }) {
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
