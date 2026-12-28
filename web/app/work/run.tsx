import { useRef, useState, type ReactNode } from "react";

import type { Called, Commit, Page, PageAt, PageStep, PageStepsRead, RunChanged, RunStory, TaskStory } from "../../client/shapes.ts";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { taskAddress } from "../journal/index.tsx";
import { KIND, listOf, Value, VIEWS } from "../folder/index.tsx";
import { lookOf } from "../looks.ts";
import { calledOf, keptSteps, pageOf, runOf, taskOf } from "../questions.ts";
import { useEveryone } from "../people/index.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { askedIn, daysAgo, isAgent, many, nameOf, pageRead, placeName, sentence, wholeTime, whyOf } from "../words.ts";
import { type Answers, type Do, useDoing } from "./doing.ts";
import { touchedByPlace, useNames, WhatItMade } from "./made.tsx";
import { PageLink, PageWith, StepMap } from "./map.tsx";
import { above, beforeIt, isLeftOut, type Made, madeBy, placeNow, saidBack, signed, toSign, trailOf, turnOf, yesesOf, type Told, type Turn } from "./says.ts";
import { changesIn, placedBy, type Seen } from "./signing.ts";
import { whoCan } from "./who.ts";

/** The page of one work: how far it is, whose turn it is, what it made and what happened. */
export function RunBox({ run }: { run: string }) {
  const { value, why, at = 0 } = useAnswer<RunStory>(runOf(run));
  if (!value) return why === undefined ? null : <p role="alert">{whyOf(why)}</p>;
  return <OneRun key={run} run={value} at={at} />;
}

function OneRun({ run, at }: { run: RunStory; at: Commit }) {
  const { me } = useSpace();
  const { playbook, steps: lines, work } = run;
  const { value: kept, why: whyNotKept } = useAnswer<{ value: { _steps?: PageStepsRead } }>(keptSteps(playbook.key, playbook.version));
  const read = kept?.value._steps;
  const now = placeNow(run);
  // A person who does a step has it for nobody, and only what happened says who it was.
  const enderOf = (name: string) => run.happened?.findLast(({ what, step }) => (what === "done" || what === "signed") && step === name)?.by;
  const steps = lines.map((line, at): PageStep => {
    const words = read?.steps[at];
    // Whoever has the step now, and not whom the words name.
    const { who: _, ...rest } = words ?? { title: line.title, says: line.says ?? line.title };
    const who = line.for ?? (at < now ? enderOf(line.name) : undefined);
    return { ...rest, ...(who && { who }) };
  });
  const made = madeBy(run);
  const { act, does, answer } = useDoing([runOf(run.run), ...(work ? [pageOf(work.page.key)] : []), ...lines.map(({ task }) => taskOf(task)), ...touchedByPlace(made)]);
  const mayWrite = me.role !== "read" && !isAgent(me.name);
  const decides = mayWrite && me.role !== "work";
  const isOver = now >= lines.length || run.stopped !== undefined;
  const isYes = yesesOf(lines, read?.steps)?.[now];
  const turn = turnOf(run, me.name, isYes);
  const isMyYes = turn.is === "mine" && turn.isYes && mayWrite;
  const isUnreadable = whyNotKept !== undefined || (kept !== undefined && !read?.steps[now]);
  const wholeList = <WhatItMade all={made} run={run.run} isOpen={!isOver} mayPlace={run.stopped === undefined && (isOver ? decides : mayWrite)} act={act} />;
  const title = work?.title ?? "this work";
  return (
    <>
      <div className="join">
        <div className="wh">
          <span className="soft">
            Follows <PageWith id={pageRead(playbook.key) ?? ""} />
            {read?.lead && (
              <>
                . <bdi>{nameOf(read.lead)}</bdi> leads
              </>
            )}
          </span>
          {mayWrite && !isOver && <Stop onStop={(why) => act("run.stop", { run: run.run, why })} />}
        </div>
        <StepMap of={title} steps={steps} stands={(at) => (isLeftOut(lines[at]!, run) ? "out" : lines[at]!.stage === "dropped" ? "" : at < now ? "ok" : at === now && !run.stopped ? "now" : "")} hasWords={read !== undefined || lines.some(({ says }) => says)} />
        <Whose turn={turn} run={run} at={at} isUnreadable={isUnreadable} steps={steps} now={now} lead={read?.lead} mayWrite={mayWrite} decides={decides} act={act} does={does} answer={answer} />
        {!isMyYes && wholeList}
        <WhatHappened run={run} />
      </div>
      <InItsList run={run} />
    </>
  );
}

/** The properties that the list of work has for this one. They come from the steps, so nobody changes them here. */
function InItsList({ run }: { run: RunStory }) {
  const { groups, columns } = listOf([run], VIEWS[0]!);
  const row = groups[0]?.rows[0];
  if (!row) return null;
  return (
    <section className="props" aria-label="Properties of this work">
      {columns.map(({ id, name, called, kind }) => (
        <div className="prop" key={id}>
          <span className="name">
            <Sign name={KIND[kind].sign} />
            {called}
          </span>
          <span className="value">
            <Value value={row.fields[name]} kind={kind} />
          </span>
        </div>
      ))}
    </section>
  );
}

type TurnOwn = { turn: Turn; run: RunStory; at: Commit; isUnreadable: boolean; steps: readonly PageStep[]; now: number; lead: string | undefined; mayWrite: boolean; decides: boolean; act: Do; does: ReturnType<typeof useDoing>["does"]; answer: Answers };

/** Whose turn it is, and what this person can do about that. */
function Whose({ turn, run, at, isUnreadable, steps, now, lead, mayWrite, decides, act, does, answer }: TurnOwn) {
  const step = run.steps[now];
  const title = steps[now]?.title ?? "";
  const it = step && { run: run.run, step: step.name };
  const byHand = (words: string, kind: "line" | "more" | "main") =>
    it && (
      <button type="button" className={kind} onClick={() => void does("run.done", it)}>
        {words}
      </button>
    );
  const choose = (isYes: boolean) => it && <ChooseWho isYes={isYes} onChoose={(to) => does("run.give", { ...it, to })} />;
  const canGoBack = steps.slice(0, now).some((_, at) => !isLeftOut(run.steps[at]!, run));
  const back = canGoBack && <SendBack steps={steps.slice(0, now)} isOff={(at) => isLeftOut(run.steps[at]!, run)} onSend={(to, why) => act("run.send_back", { run: run.run, to: run.steps[to]!.name, why })} />;
  const acts = (inside: ReactNode) => mayWrite && <div className="acts">{inside}</div>;
  const left = leftOut(beforeIt(run).left);
  switch (turn.is) {
    case "stopped":
      return (
        <p>
          Stopped by <bdi>{nameOf(turn.by)}</bdi>: <bdi>{turn.why}</bdi>
        </p>
      );
    case "unknown":
      return isUnreadable ? <p>The steps of this work cannot be read, so nobody can go on with it here.</p> : <p className="soft">Opening…</p>;
    case "over":
      return <p>{left ? `${left}${beforeIt(run).left.length < steps.length ? ", and all others are done" : ""}.` : "All steps are done."}</p>;
    case "undecided":
      return (
        <p>
          Before the next step, someone must say yes to {turn.pages.length ? <Pages all={turn.pages} /> : "what was made"}.
        </p>
      );
    case "nobody":
      return (
        <>
          <p>
            {turn.left ? (
              <>
                <bdi>{nameOf(turn.left)}</bdi> has left the team, so a person must say who does “<bdi>{title}</bdi>”.
              </>
            ) : (
              <>
                The text names nobody for “<bdi>{title}</bdi>”.
              </>
            )}
          </p>
          {acts(
            <>
              {choose(turn.isYes)}
              {!turn.isYes && byHand("I did it", "line")}
            </>,
          )}
        </>
      );
    case "stuck":
      return (
        <Stuck turn={turn} mayAnswer={decides} answer={answer}>
          {(own) =>
            acts(
              <>
                {own}
                {choose(false)}
                {byHand("Done by hand", "more")}
              </>,
            )
          }
        </Stuck>
      );
    case "agent":
      return (
        <>
          <p>
            {turn.isAtWork ? (
              <span className="wait">
                <bdi>{nameOf(turn.who)}</bdi> works on it…
              </span>
            ) : (
              <>
                Waits for <bdi>{nameOf(turn.who)}</bdi>. It takes this up when it works, wherever it runs.
              </>
            )}
          </p>
          {/* Whoever holds a step ends it. */}
          {!turn.isAtWork && acts(byHand("Done by hand", "more"))}
        </>
      );
    case "other":
      return (
        <p>
          Waits for <bdi>{nameOf(turn.who)}</bdi>.
        </p>
      );
    case "mine":
      if (!mayWrite) return <p>Waits for you, but you can only read here.</p>;
      if (!turn.isYes)
        return (
          <>
            <p>
              <b>This step is yours.</b>
            </p>{" "}
            <SentBack run={run} step={step!.name} />
            {acts(
              <>
                {byHand("Done", "main")}
                {back}
              </>,
            )}
          </>
        );
      return <MyYes key={step!.name} run={run} at={at} step={step!.name} lead={lead} decides={decides} mayWrite={mayWrite} act={act} back={back} choose={choose(true)} />;
  }
}

/** Which steps nobody did, as the first half of a sentence. Nothing if somebody did each. */
const leftOut = (left: readonly number[]): string => (left.length ? `${left.length > 1 ? "Steps" : "Step"} ${new Intl.ListFormat("en-GB").format(left.map(String))} ${left.length > 1 ? "were" : "was"} left out` : "");

/** Whoever does a step again reads what was wrong with it. */
function SentBack({ run, step }: { run: RunStory; step: string }) {
  const said = saidBack(run, step);
  if (!said) return null;
  return (
    <p className="soft">
      Sent back by <bdi>{nameOf(said.by)}</bdi>: “<bdi>{said.why}</bdi>”
    </p>
  );
}

/** A step that an agent has and does not go on with. Only what the agent wrote itself is shown as its words, and has an
 * answer. Its task knows which of the two it is. `children` draws the buttons, with that for the answer first. */
function Stuck({ turn: { who, why, task }, mayAnswer, answer, children }: { turn: Extract<Turn, { is: "stuck" }>; mayAnswer: boolean; answer: Answers; children: (own: ReactNode) => ReactNode }) {
  const { value } = useAnswer<TaskStory>(taskOf(task));
  const { href, onOpen } = useGoing().link(taskAddress(task));
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  const line = value?.line;
  const asks = line && askedIn(line);
  const look = (
    <a className="nm" href={href} onClick={onOpen}>
      Look at the task
    </a>
  );
  if (!line || asks === undefined) {
    return (
      <>
        <p>
          {line ? sentence(why) : "Waits for a person."} {look}
        </p>
        {children(null)}
      </>
    );
  }
  return (
    <>
      <p>
        <b>
          <bdi>{nameOf(who)}</bdi> asks:
        </b>{" "}
        “<bdi>{asks}</bdi>” {look}
      </p>
      {children(
        mayAnswer && (
          <>
            <button ref={button} type="button" className="main" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
              Answer
            </button>
            <OneLine
              name="Your answer"
              hint="One sentence"
              at={() => button.current}
              isOpen={isOpen}
              onClose={() => setOpen(false)}
              onSend={async (text) => {
                await answer(task, line.version, text);
                setOpen(false);
              }}
            />
          </>
        ),
      )}
    </>
  );
}

type YesOwn = { run: RunStory; at: Commit; step: string; lead: string | undefined; decides: boolean; mayWrite: boolean; act: Do; back: ReactNode; choose: ReactNode };

/** The yes of a work. A person signs exactly what stood here when they began to read, with its version and its place. If
 * any of that changed, there is no yes to give before they took the new list. */
function MyYes({ run, at, step, lead, decides, mayWrite, act, back, choose }: YesOwn) {
  const { say, tell } = useTelling();
  const all = toSign(run);
  const top = useRef<HTMLParagraphElement>(null);
  const [seen, setSeen] = useState<readonly Seen[]>(all);
  const { changes, isComing } = changesIn(seen, all, at);
  const others = madeBy(run).filter(({ what }) => !all.some((one) => one.what.key === what.key));
  const place: Do = async (name, ask) => {
    const said = await act<typeof name, RunChanged>(name, ask);
    if (name === "run.place") setSeen((now) => placedBy(now, ask as Parameters<typeof placedBy>[1], said.commit));
    return said as never;
  };
  const [isSending, setSending] = useState(false);
  const goes = all.filter(({ is_draft: isDraft, place }) => isDraft && place !== undefined);
  const nameOfPage = useNames(goes.map(({ place }) => place));
  const { left, back: backs } = beforeIt(run);
  const were = leftOut(left);
  const sign = async () => {
    if (isSending || changes.length || isComing) return;
    setSending(true);
    try {
      await act("run.sign", signed(run.run, step, all));
      const to = goes[0]?.place && above(goes[0].place);
      if (goes.length > 1) say({ says: `${many(goes.length, "result")} are in their places now.` });
      else if (to) say({ says: `It is in ${nameOfPage(to)} now.` });
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <>
      <p ref={top} tabIndex={-1}>
        <b>{decides ? "Your yes is needed." : "A yes is needed."}</b>
        {all.length > 0 && " Read what was made:"}
      </p>
      <SentBack run={run} step={step} />
      {(lead || were) && (
        <p className="soft">
          {were ? `${were}.` : "Every step before yours is done."} {backs ? `Sent back and corrected on the way: ${backs}.` : "Nothing was sent back."}
        </p>
      )}
      <WhatItMade all={all} run={run.run} isOpen mayPlace={mayWrite} act={place} />
      <NotInThisYes all={others} />
      {!decides && <p>You may not say yes in this space. Choose someone who may.</p>}
      <div className="acts">
        {decides ? (
          changes.length === 0 && (
            <button type="button" className="main" disabled={isSending || isComing} onClick={() => void sign()}>
              Yes, sign it
            </button>
          )
        ) : (
          mayWrite && choose
        )}
        {mayWrite && back}
      </div>
      {/* It is there before anything changed, so that whoever cannot see it hears the change. And it stands below the
          buttons: when it goes, none of them comes under the finger that pressed here. */}
      <div role="status">
        {changes.length > 0 && <p>This changed while you were reading. Read it again before you sign:</p>}
        {changes.map(({ key, title, did }) => (
          <p key={key}>
            “<bdi>{title}</bdi>” {did}.
          </p>
        ))}
      </div>
      {decides && changes.length > 0 && (
        <div className="acts">
          <button
            type="button"
            className="line"
            onClick={() => {
              setSeen(all);
              top.current?.focus();
            }}
          >
            I have read it
          </button>
        </div>
      )}
    </>
  );
}

/** What the work made and this yes does not cover, such as a mandate. */
function NotInThisYes({ all }: { all: readonly Made[] }) {
  if (!all.length) return null;
  return (
    <div className="outs" role="group" aria-label="Not part of this yes">
      <b>Not part of this yes</b>
      {all.map(({ what, title, by, why }) => (
        <div key={what.key} className="out">
          <Tile look={lookOf(what.key, {})} />
          <span className="on">
            <PageLink page={what.key} version={what.version}>
              {title}
            </PageLink>
            {by && (
              <span className="soft">
                <bdi>{nameOf(by)}</bdi>
              </span>
            )}
          </span>
          {why && <p className="soft">{sentence(why)}</p>}
        </div>
      ))}
    </div>
  );
}

function Pages({ all }: { all: readonly PageAt[] }) {
  const { value } = useAnswer<Called>(calledOf(all.map(({ key }) => key)));
  return all.map(({ key }, at) => (
    <span key={key}>
      {at > 0 && ", "}
      <PageLink page={key}>{value?.names[key] ?? placeName(key)}</PageLink>
    </span>
  ));
}

function ChooseWho({ isYes, onChoose }: { isYes: boolean; onChoose: (who: string) => Promise<boolean> }) {
  const { all } = useEveryone();
  const items = all && whoCan(all, isYes).map((name): MenuItem => ({ id: name, name: nameOf(name), sign: isAgent(name) ? "agent" : "person", ...(isAgent(name) && { says: "Agent" }) }));
  return (
    <Menu
      trigger={
        <button type="button" className="line">
          Choose who does it
        </button>
      }
      groups={[{ items: items ?? [{ id: "", name: "Opening…", isOff: true }] }]}
      onChoose={(who) => void onChoose(who)}
    />
  );
}

function Stop({ onStop }: { onStop: (why: string) => Promise<unknown> }) {
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <button ref={button} type="button" className="more" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Stop
      </button>
      <OneLine
        name="Why? What was made stays."
        hint="One sentence"
        at={() => button.current}
        isOpen={isOpen}
        onClose={() => setOpen(false)}
        onSend={async (why) => {
          await onStop(why);
          setOpen(false);
        }}
      />
    </>
  );
}

/** First the step, then what is wrong. Whoever does that step again reads it. */
function SendBack({ steps, isOff, onSend }: { steps: readonly PageStep[]; isOff: (at: number) => boolean; onSend: (to: number, why: string) => Promise<unknown> }) {
  const button = useRef<HTMLButtonElement>(null);
  const [to, setTo] = useState<number>();
  const close = () => setTo(undefined);
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" className="line">
            Send back
          </button>
        }
        groups={[{ name: "Back to which step?", items: steps.flatMap(({ title, who }, at) => (isOff(at) ? [] : [{ id: String(at), name: `${at + 1}. ${title}`, isLeading: true, ...(who && { says: nameOf(who) }) }])) }]}
        onChoose={(id) => setTo(Number(id))}
      />
      <OneLine
        name="What is wrong?"
        hint="One sentence"
        at={() => button.current}
        isOpen={to !== undefined}
        onClose={close}
        onSend={async (why) => {
          await onSend(to!, why);
          close();
        }}
      />
    </>
  );
}

const isDraft = (key: string) => key.startsWith("sys/drafts/");

/** What a draft is called that is no result, such as a page that came with sending the work back. No list has its name. */
function DraftName({ page, version }: { page: string; version: number }) {
  const { value } = useAnswer<Page>(pageOf(page, version));
  return value?.title ?? "a page";
}

function WhatHappened({ run }: { run: RunStory }) {
  const all = trailOf(run);
  // A draft is called what the work says, since its own place is only a number.
  const titles = new Map(madeBy(run).map(({ what, title }) => [what.key, title]));
  const pages = [...new Set(all.flatMap(({ gave }) => gave.map(({ key }) => key)))].filter((key) => !titles.has(key) && !isDraft(key)).sort();
  const { value } = useAnswer<Called>(calledOf(pages));
  const line = ({ by, did, isStart, why, at, gave }: Told, place: number) => (
    <div key={place}>
      {isStart ? (
        <bdi>{nameOf(by)}</bdi>
      ) : (
        <b>
          <bdi>{nameOf(by)}</bdi>
        </b>
      )}{" "}
      {did}
      {why && (
        <>
          : <bdi>{why}</bdi>
        </>
      )}
      {gave.map(({ key, version }) => (
        <span key={key}>
          {" "}
          <PageLink page={key} version={version}>
            {titles.get(key) ?? (isDraft(key) ? <DraftName page={key} version={version} /> : (value?.names[key] ?? placeName(key)))}
          </PageLink>
        </span>
      ))}{" "}
      <span className="soft">
        <time dateTime={at} title={wholeTime(Date.parse(at))}>
          {daysAgo(Date.parse(at), Date.now())}
        </time>
      </span>
    </div>
  );
  if (!all.length) return null;
  return (
    <details open={all.some(({ isStart }) => !isStart)}>
      <summary>What happened</summary>
      <div className="trail">{all.map(line)}</div>
    </details>
  );
}
