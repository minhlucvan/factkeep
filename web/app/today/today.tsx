import { Fragment, useId, useState, type ReactNode } from "react";

import type { Accepted, AllAlike, Aside, Beginning as Space, BriefShown, Doubt, Doubts, Few, Graph, HandIns, MandateDay, Mentioned, MyTasks, NeedsYes, PageAt, PastDay, TaskLine, Today as Answer, Undecided, WaitingOne } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { isSign, Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, usePersonalSpace, useRecentPages, Waiting } from "../frame/index.tsx";
import { StoppedThemselves } from "../harness/index.ts";
import { toPage } from "../heights.ts";
import { pageAddress, whoDid } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { agentOf } from "../brief.ts";
import { useNewPage } from "../new-page.tsx";
import { useAll } from "../parts.ts";
import { acceptedBy, ALIKE, BEGINNING, DOUBTS, graphOf, HAND_INS, INBOX, minutesAhead, myTasks, oneWaiting, pastDay, stepsWith, TODAY } from "../questions.ts";
import { dayName, NewWork, TaskItem, useNames, useTaskActs, whereIs } from "../tasks/index.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWatching } from "../using.tsx";
import { dayId, daysAgo, isUnknown, mandateAddress, mandateName, many, nameOf, wayName, wholeTime, whyOf } from "../words.ts";
import { allThatWaits, countOf, dayBefore, daysFrom, doneToday, doubtsBeside, greeting, inRow, isElsewhere, isTakenFor, oldPages, pastRows, tasksOn, topOf, valuesBeside, type Day, type OneThing } from "./going.ts";
import { Review } from "./review.tsx";
import { acceptedRow, mandateSays, newsRow, oncePerPage, pageOfSteps, sampleRow, viewRow, yesRow, type DayRow } from "./rows.ts";
import { asksOf, needed, overYes } from "../waits.ts";
import { talkAddress, useRowOf } from "./thing.ts";
import "./today.css";

/** So much news stands there before a press. What waits for this person is never behind one. */
const FIRST = 5;
/** Of so many the rows say what changes. The others say who did it. */
const SHORT = 8;

/** What a person looks at first: what waits for them, their day, what went without them, and where they were. */
export function Today({ query }: { query: URLSearchParams }) {
  const { me } = useSpace();
  const { value, why } = useAnswer<Answer>(TODAY);
  const decides = me.role === "approve" || me.role === "manage";
  const { things, total: all, isReady } = useThings(value, decides);
  const [chosen, setChosen] = useState<string>();
  const now = new Date();
  const days = daysFrom(now);
  const before = dayBefore(now);
  const past = useAnswer<PastDay>(chosen === before.id ? pastDay(before.id, minutesAhead(now)) : null);
  const shown = [before, ...days].find(({ id }) => id === chosen) ?? days[0]!;
  const isToday = shown.id === days[0]?.id;
  const start = query.get("go");
  const { value: doubts, why: whyNoDoubts } = useAnswer<Doubts>(decides ? DOUBTS : null);
  const again = doubtsBeside(doubts?.doubted ?? [], things);
  const { value: inbox, why: whyNoInbox } = useAnswer<Undecided>(decides ? INBOX : null);
  const { value: graph, why: whyNoGraph } = useAnswer<Graph>(decides ? graphOf() : null);
  const changed = graph && value ? overYes(graph, value, decides) : [];
  const values = valuesBeside(inbox ?? {}, again, things, changed);
  const isKnown = !decides || ((inbox !== undefined || whyNoInbox !== undefined) && (doubts !== undefined || whyNoDoubts !== undefined) && (graph !== undefined || whyNoGraph !== undefined));
  const top = topOf({ all, doubts: again.length, tips: values.tips, changed: changed.length, isKnown });
  const mine = useAnswer<MyTasks>(myTasks(dayId(now)));
  if (start !== null) return value && isReady ? <Review things={things} total={all} start={start} canWait={value.aside_total !== undefined} /> : <Page look={LOOKS.today} title="Today"><Waiting why={why} /></Page>;
  return (
    <Page look={LOOKS.today} title={isToday ? greeting(now.getHours(), nameOf(me.name)) : shown === before ? "Yesterday" : shown.id === days[1]?.id ? "Tomorrow" : (shown.long.split(" ")[0] ?? "")} short="Today">
      <div className="today">
        <p className="soft">{shown.long}</p>
        <Week days={[before, ...days]} now={days[0]?.id} at={shown.id} hasDot={(id) => (id === days[0]?.id ? all > 0 : mine.value !== undefined && tasksOn(mine.value, id).length > 0)} onChoose={setChosen} />
        {isToday ? (
          <>
            {decides && <Beginning />}
            {!value || !isReady || top === "unknown" ? (
              <Waiting why={why} />
            ) : top === "quiet" ? (
              (value.aside ?? []).length > 0 && <AsideLine all={value.aside ?? []} />
            ) : (
              <Waits things={things} all={all} decides={decides} day={value} />
            )}
            {isReady && changed.length > 0 && <Changed all={changed} />}
            {isReady && graph && <OutOfDate graph={graph} />}
            {isReady && again.length > 0 && <LookAgain all={again} />}
            {isReady && values.total > 0 && <NewValues {...values} />}
            {isReady && values.tips > 0 && <NewTips />}
            {!isUnknown(mine.why) && <YourDay mine={mine.value} why={mine.why} />}
            {/* It waits for the part above, which would push it down. */}
            {value && (mine.value !== undefined || mine.why !== undefined) && <Rest day={value} decides={decides} />}
            <StoppedThemselves />
            <Recent />
          </>
        ) : shown === before ? (
          <DayBefore past={past.value} why={past.why} />
        ) : (
          !isUnknown(mine.why) && <OneDay mine={mine.value} why={mine.why} day={shown.id} />
        )}
      </div>
    </Page>
  );
}

/** All that waits, with each page once, and how much that is. Until it is known on which page some steps stand, nothing is
 * shown: a row that looks another way a moment later would move under whoever wants to press it. */
function useThings(day: Answer | undefined, decides: boolean): { things: OneThing[]; total: number; isReady: boolean } {
  const { answers } = useSpace();
  const few = day && needed(day, decides);
  const alike = useAnswer<AllAlike>(decides ? ALIKE : null);
  const handed = useAnswer<HandIns>(decides ? HAND_INS : null);
  const steps = (few?.list ?? []).flatMap((one) => ("run" in one ? [] : (pageOfSteps(one) ?? []))).map(stepsWith);
  useWatching(steps);
  const told = (question: string) => answers.read(question);
  if (!day || !few) return { things: [], total: 0, isReady: false };
  const pageWith = (id: string) => (told(stepsWith(id)).answer?.value as { page: PageAt } | undefined)?.page.key;
  const once = oncePerPage(few, pageWith);
  const isReady = (!decides || [alike, handed].every(({ value, why }) => value !== undefined || why !== undefined)) && steps.every((question) => told(question).answer !== undefined || told(question).why !== undefined);
  return { things: allThatWaits(day, decides, once, alike.value?.groups, handed.value?.hand_ins), total: once.total + (decides ? (day.stopped?.total ?? 0) + (handed.value?.hand_ins.length ?? 0) : 0) + (day.questions?.total ?? 0) + asksOf(day), isReady };
}

/** Yesterday, this day and six more. A dot says that something waits on that day, or ends on it. */
function Week({ days, now, at, hasDot, onChoose }: { days: readonly Day[]; now: string | undefined; at: string; hasDot: (id: string) => boolean; onChoose: (id: string) => void }) {
  return (
    <div className="week" role="group" aria-label="Days">
      {days.map(({ id, short, number, long }) => (
        <button key={id} type="button" aria-pressed={id === at} aria-label={`${long}${hasDot(id) ? (id === now ? ", something waits" : ", a task") : ""}`} className={id === now ? "now" : undefined} onClick={() => onChoose(id)}>
          <small>{short}</small>
          <b>{number}</b>
          <i className={hasDot(id) ? undefined : "no"} />
        </button>
      ))}
    </div>
  );
}

function Section({ name, side, children }: { name: string; side?: ReactNode; children: ReactNode }) {
  const title = useId();
  return (
    <section className="part" aria-labelledby={title}>
      <div className="part-head">
        <h2 id={title}>{name}</h2>
        {side}
      </div>
      {children}
    </section>
  );
}

/** What waits, and the way through all of it. */
function Waits({ things, all, decides, day: { aside = [], briefs = [], mentions = [] } }: { things: readonly OneThing[]; all: number; decides: boolean; day: Answer }) {
  const { link } = useGoing();
  const { values } = useAll<WaitingOne>(things.slice(0, SHORT).flatMap((thing) => (thing.is === "yes" && decides && !isElsewhere(thing.one) ? [oneWaiting(thing.id)] : [])));
  const [first] = things;
  const start = first && link(`/today?go=${encodeURIComponent(first.id)}`);
  const left = all - countOf(things);
  return (
    <Section
      name={all ? `${all.toLocaleString("en-GB")} ${all === 1 ? "thing waits" : "things wait"} for you` : "Nothing waits for you"}
      side={
        start && (
          <a className="button main" href={start.href} onClick={start.onOpen}>
            {all === 1 ? "Look at it" : "Go through them"}
          </a>
        )
      }
    >
      {all ? (
        <ul data-list="" className="rows" aria-label="What waits for you">
          {things.filter(({ is }) => is !== "brief" && is !== "talk").map((thing) => (
            <OneRow key={thing.id} thing={thing} known={values.find(({ key }) => key === thing.id)} />
          ))}
          <Briefs all={briefs} />
          <Mentions all={mentions} />
        </ul>
      ) : (
        <p className="soft">Your agents ask when they need you.</p>
      )}
      {left > 0 && <p className="soft small">{`${left.toLocaleString("en-GB")} more come when these are done.`}</p>}
      {aside.length > 0 && <AsideLine all={aside} />}
    </Section>
  );
}

/** The pages that an agent would make for this person. A press opens the window in which they say which. */
function Briefs({ all }: { all: readonly BriefShown[] }) {
  const open = useNewPage();
  return all.map((brief) => (
    <li key={brief.brief}>
      <Tile look={LOOKS.agent} />
      <div className="w">
        <b>
          <button type="button" aria-haspopup="dialog" onClick={() => open?.(brief.place, { brief })}>
            <bdi>{brief.text}</bdi>
          </button>
        </b>
        <small>
          <bdi>{`${agentOf(brief)} would make ${many(brief.pages.length, "page")}`}</bdi>
        </small>
      </div>
    </li>
  ));
}

/** Where somebody named this person. An answer there, or the end of the thread, takes the row away. */
function Mentions({ all }: { all: readonly Mentioned[] }) {
  const { link } = useGoing();
  const called = useNames(all.map(({ page }) => page.key));
  return all.map(({ thread, page, by, at, text }) => {
    const { href, onOpen } = link(talkAddress({ page, thread }));
    const when = Date.parse(at);
    return (
      <li key={thread}>
        <Tile look={{ sign: "ask", tone: "blue" }} />
        <div className="w">
          <b>
            <a href={href} onClick={onOpen}>
              <bdi>{called(page.key)}</bdi>
            </a>
          </b>
          <small>
            <bdi>{`${nameOf(by)} wrote to you: “${text}”`}</bdi>
          </small>
        </div>
        <time className="soft r" dateTime={at} title={wholeTime(when)}>
          {daysAgo(when, Date.now())}
        </time>
      </li>
    );
  });
}

/** What was made with a tip that a person refused later. Its page asks whether it still holds. */
function LookAgain({ all }: { all: readonly Doubt[] }) {
  const { link } = useGoing();
  const called = useNames(all.flatMap(({ key, because }) => [key, because.key]));
  return (
    <Section name="Is this still right?">
      <ul data-list="" className="rows" aria-label="Is this still right?">
        {all.map(({ key, version, because }) => {
          const { href, onOpen } = link(`/w/${key}?v=${version}`);
          return (
            <li key={`${key}@${version}`}>
              <Tile look={lookOf(key, {})} />
              <div className="w">
                <b>
                  <a href={href} onClick={onOpen}>
                    <bdi>{called(key)}</bdi>
                  </a>
                </b>
                <small>
                  <bdi>{`Made with the tip “${called(because.key)}”, which a person refused later`}</bdi>
                </small>
              </div>
              <Label tone="orange">In doubt</Label>
            </li>
          );
        })}
      </ul>
    </Section>
  );
}

/** The values that somebody changed after a yes. By the rule of what waits nobody is asked about a value alone, but this line
 * comes first, so that no new number stands in the place of an approved one unseen. */
function Changed({ all }: { all: readonly { key: string; was: string; now: string }[] }) {
  const called = useNames(all.map(({ key }) => key));
  const says = all.length === 1 ? "This value changed after a yes, and nobody approved the new one" : `${all.length.toLocaleString("en-GB")} values changed after a yes, and nobody approved the new ones`;
  return <Quiet says={says} list={all.map(({ key, was, now }) => ({ key, name: called(key), more: `${shortly(was)} → ${shortly(now)}`, about: wayName(key), to: `/w/${key}` }))} />;
}
const shortly = (value: string): string => ([...value].length > 24 ? `${[...value].slice(0, 24).join("")}…` : value);

/** The pages that this person approved and that rest on something newer now. Nothing waits for them, so they are one quiet
 * line. If a space is too large for its graph, the server names none, and nothing stands here. */
function OutOfDate({ graph }: { graph: Graph }) {
  const { me } = useSpace();
  const list = oldPages(graph, me.name);
  if (!list.length) return null;
  return <Quiet says={list.length === 1 ? "A page that you approved is out of date" : `${list.length.toLocaleString("en-GB")} pages that you approved are out of date`} list={list.map(({ key, title }) => ({ key, name: title, to: pageAddress(key) }))} />;
}

/** So many names stand in the line itself. More open with a press. */
const IN_LINE = 3;

/** The values that nobody decided on. Nothing waits for them, so they stay one quiet line. */
function NewValues({ list, total }: { list: readonly { key: string }[]; total: number }) {
  const called = useNames(list.map(({ key }) => key));
  const says = `Nobody approved ${total === 1 ? "this value" : total <= IN_LINE ? "these values" : `${total.toLocaleString("en-GB")} values`} yet`;
  return <Quiet says={says} list={list.map(({ key }) => ({ key, name: called(key), about: wayName(key), to: `/w/${key}` }))} total={total} />;
}

/** One line that asks for nothing, with the names in it or behind a press. */
function Quiet({ says, list, total = list.length }: { says: string; list: readonly { key: string; name: string; more?: string; about?: string; to: string }[]; total?: number }) {
  const { link } = useGoing();
  const way = ({ name, more, about, to }: (typeof list)[number]) => {
    const { href, onOpen } = link(to);
    return (
      <>
        <a href={href} title={about} onClick={onOpen}>
          <bdi>{name}</bdi>
        </a>
        {more && <bdi>{` ${more}`}</bdi>}
      </>
    );
  };
  if (total <= IN_LINE)
    return (
      <p className="own-changes soft small">
        {says}:{" "}
        {list.map((one, place) => (
          <Fragment key={one.key}>
            {place > 0 && ", "}
            {way(one)}
          </Fragment>
        ))}
      </p>
    );
  return (
    <details className="own-changes soft small">
      <summary>{says}</summary>
      <ul data-list="" aria-label={says}>
        {list.map((one) => (
          <li key={one.key}>{way(one)}</li>
        ))}
      </ul>
      {total > list.length && <p>{`These are the first ${list.length}.`}</p>}
    </details>
  );
}

/** Nothing waits for these either: until a yes, only the agent that wrote a tip gets it. */
function NewTips() {
  const { href, onOpen } = useGoing().link("/tips");
  return (
    <p className="own-changes soft small">
      Your agents learned something that nobody approved yet:{" "}
      <a href={href} onClick={onOpen}>
        read it
      </a>
    </p>
  );
}

/** What this person put aside, each with its day. One press brings it back. */
function AsideLine({ all }: { all: readonly Aside[] }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const back = async ({ key, version, title }: Aside) => {
    try {
      await space.act("/v1/do/today.later", { key, version }, [TODAY]);
      say({ says: `${title} waits for you again.` });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  return (
    <p className="soft small put-aside">
      Later:{" "}
      {all.map((one, place) => (
        <Fragment key={one.key}>
          {place > 0 && ", "}
          <button type="button" title="Bring it back now" onClick={() => void back(one)}>
            <bdi>{one.title}</bdi>
          </button>{" "}
          {dayName(one.until)}
        </Fragment>
      ))}
    </p>
  );
}

function OneRow({ thing, known }: { thing: OneThing; known: WaitingOne | undefined }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { name, look, who, says, to } = useRowOf(thing);
  // A plan is read on its own page, and the yes stands there.
  const isPlan = thing.is === "yes" && thing.one.kind === "plan";
  const { href, onOpen } = link(isPlan && to ? to : `/today?go=${encodeURIComponent(thing.id)}`);
  const at = Date.parse(thing.at);
  return (
    <li>
      <Tile look={look} />
      <div className="w">
        <b>
          <a href={href} onClick={onOpen}>
            <bdi>{name}</bdi>
          </a>
        </b>
        <small>
          <bdi>{thing.is === "alike" ? `${whoDid(who, me.name)}, in ${says}` : inRow(says, known)}</bdi>
        </small>
      </div>
      {thing.tag && <Label tone="orange">{thing.tag}</Label>}
      <time className="soft r" dateTime={thing.at} title={wholeTime(at)}>
        {daysAgo(at, Date.now())}
      </time>
    </li>
  );
}

/** The tasks of this person. What ends this week stands open, and the rest is one press away. */
export function YourDay({ mine, why }: { mine: MyTasks | undefined; why: unknown }) {
  const { this_week = [], this_week_total = 0, later = [], later_total = 0, asked = [], asked_total = 0, done = [] } = mine ?? {};
  const today = doneToday(done, new Date());
  // A day without a task needs no words, and nobody is told of a part that is not there yet.
  if (mine ? !this_week.length && !today.length && !later.length && !asked.length : why === undefined) return null;
  return (
    <Section name="Your day" side={<NewWork isQuiet />}>
      {!mine ? (
        <Waiting why={why} />
      ) : (
        <TaskGroup
          mine={mine}
          groups={[
            { name: "This week", lines: [...this_week, ...today], total: this_week_total + today.length, isOpen: true, isMine: true },
            { name: "Coming up", lines: later, total: later_total, isUnfolded: !this_week.length, isMine: true },
            { name: "You asked others", lines: asked, total: asked_total },
          ]}
        />
      )}
    </Section>
  );
}

/** What went on yesterday. */
function DayBefore({ past, why }: { past: PastDay | undefined; why: unknown }) {
  if (isUnknown(why)) return <p className="soft">This server does not tell of days that are over.</p>;
  if (!past) return <Waiting why={why} />;
  const { decided, finished, without } = pastRows(past);
  const parts = [
    { name: "You decided", rows: decided, total: past.decided_total, none: "You decided nothing on this day." },
    { name: "Done", rows: finished, total: past.finished_total, none: "You finished no task on this day." },
    { name: "Went without you", rows: without, total: without.length, none: "Nothing." },
  ];
  return parts.map(({ name, rows, total, none }) => (
    <Section key={name} name={name}>
      <div className="news">
        {rows.length ? (
          <section>
            <ul data-list="" aria-label={name}>
              {rows.map((row) => (
                <Row key={row.id} row={row} />
              ))}
            </ul>
          </section>
        ) : (
          <p className="soft">{none}</p>
        )}
        {total > rows.length && <p className="soft small">{`${rows.length} of ${total.toLocaleString("en-GB")} are shown. The others stand in the journal.`}</p>}
      </div>
    </Section>
  ));
}

function OneDay({ mine, why, day }: { mine: MyTasks | undefined; why: unknown; day: string }) {
  const lines = mine ? tasksOn(mine, day) : [];
  return (
    <Section name="Your tasks" side={<NewWork isQuiet />}>
      {mine ? <TaskGroup mine={mine} groups={[{ name: "Tasks of this day", lines, total: lines.length, none: "Nothing for this day.", isOpen: true }]} /> : <Waiting why={why} />}
    </Section>
  );
}

type Group = { name: string; lines: readonly TaskLine[]; total: number; none?: string; isOpen?: boolean; isUnfolded?: boolean; isMine?: boolean };
/** Takes a task for this day, or puts it back. Only this person learns of it: the last day of the task is for everyone, and
 * stays. What ends today is in the day anyway, and a server that cannot keep this names no `days`. */
function ForToday({ line, mine, acts }: { line: TaskLine; mine: MyTasks; acts: ReturnType<typeof useTaskActs> }) {
  const now = dayId(new Date());
  const isNow = isTakenFor(mine, line.key, now);
  if (!mine.days || ["done", "dropped"].includes(whereIs(line)) || (!isNow && line.until === now)) return null;
  return (
    <button type="button" className="for-today" onClick={() => void acts.take(line, isNow ? undefined : now, isNow ? "It is not for today any more." : "It is for today.")}>
      {isNow ? "Not today" : "Do it today"}
    </button>
  );
}

function TaskGroup({ mine, groups }: { mine: MyTasks; groups: readonly Group[] }) {
  const acts = useTaskActs();
  const called = useNames(groups.flatMap(({ lines }) => lines.flatMap(({ page, made = [] }) => [...(page ? [page] : []), ...made.map(({ key }) => key)])));
  const list = ({ name, lines, total, isMine }: Group) => (
    <>
      <ul data-list="" className="tls" aria-label={name}>
        {lines.map((line) => (
          <TaskItem key={line.key} line={line} called={called} acts={acts} more={isMine && <ForToday line={line} mine={mine} acts={acts} />} />
        ))}
      </ul>
      {total > lines.length && <p className="soft small">{`${lines.length} of ${total.toLocaleString("en-GB")} are shown. The others stand in Tasks.`}</p>}
    </>
  );
  return (
    <>
      {groups.map((group) =>
        group.isOpen ? (
          <Fragment key={group.name}>{group.lines.length ? list(group) : group.none && <p className="soft">{group.none}</p>}</Fragment>
        ) : group.lines.length ? (
          <details key={group.name} className="more-tasks" open={group.isUnfolded}>
            <summary>
              {group.name} <span className="soft">{group.total.toLocaleString("en-GB")}</span>
            </summary>
            {list(group)}
          </details>
        ) : null,
      )}
    </>
  );
}

/** What went on without this person. */
export function Rest({ day, decides }: { day: Answer; decides: boolean }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { mandates = [], sample = [], views = [], own, news, upto, unreadable = [] } = day;
  const all = link("/journal");
  if (!mandates.length && !views.length && !(decides && sample.length) && !news?.total && !own?.total && !unreadable.length) return null;
  return (
    <Section
      name="Went without you"
      side={
        <a className="soft quiet-link" href={all.href} onClick={all.onOpen}>
          Everything
        </a>
      }
    >
      <div className="news">
        <Part name="Views that no longer work" few={{ list: views, total: views.length, complete: true }} row={viewRow} first={FIRST} />
        <Mandates all={mandates} />
        {decides && <Part name="Picked by chance, so that you see how it goes" few={{ list: sample, total: sample.length, complete: true }} row={sampleRow} first={FIRST} />}
        <Part name="New since you last looked" few={news} row={(one) => newsRow(one, me.name)} first={FIRST}>
          <Seen upto={upto} />
        </Part>
        <OwnChanges own={own} />
        {unreadable.length > 0 && <p className="soft small calm">{`${unreadable.length} of what belongs here cannot be read.`}</p>}
      </div>
    </Section>
  );
}

/** The pages where this person was last, in this window. */
function Recent() {
  const { link } = useGoing();
  const pages = useRecentPages().filter(({ to }) => !to.startsWith("/today")).slice(0, 4);
  if (!pages.length) return null;
  return (
    <Section name="Go on where you were">
      <div className="recent">
        {pages.map(({ to, name, sign }) => {
          const { href, onOpen } = link(to);
          return (
            <a key={to} className="button line" href={href} onClick={onOpen}>
              <Sign name={isSign(sign) ? sign : "doc"} />
              <bdi>{name}</bdi>
            </a>
          );
        })}
      </div>
    </Section>
  );
}

/** Whoever signs in begins here, and in a new space the first steps stand on another page. */
function Beginning() {
  const { value } = useAnswer<Space>(BEGINNING);
  const steps = useGoing().link("/pages");
  const personal = usePersonalSpace();
  if (personal !== false || !value?.is_new || value.folders?.some(({ approved, pages }) => approved && pages > 0)) return null;
  return (
    <p className="set-up">
      <a href={steps.href} onClick={steps.onOpen}>
        Set up this space
      </a>
    </p>
  );
}

/** What was approved ahead of time did this. Each line opens all that it accepted. */
function Mandates({ all }: { all: MandateDay[] }) {
  const title = useId();
  if (!all.length) return null;
  return (
    <section aria-labelledby={title}>
      <h3 id={title}>
        Done without asking you
      </h3>
      {all.map((one) => (
        <Mandate key={one.mandate} one={one} />
      ))}
    </section>
  );
}

function Mandate({ one }: { one: MandateDay }) {
  const [isOpen, setOpen] = useState(false);
  const { href, onOpen } = useGoing().link(mandateAddress(one.mandate));
  return (
    <details className="mandate opens" onToggle={({ currentTarget }) => setOpen(currentTarget.open)}>
      <summary>
        <b>
          <bdi>{mandateName(one.mandate, one.title)}</bdi>
        </b> <span className="soft">{mandateSays(one).join(". ")}</span>
      </summary>
      {isOpen && (
        <>
          <p>
            <a href={href} onClick={onOpen}>
              All about this mandate
            </a>
          </p>
          <AllAccepted one={one} />
        </>
      )}
    </details>
  );
}

function AllAccepted({ one: { mandate, title } }: { one: MandateDay }) {
  const [isWhole, setWhole] = useState(false);
  const { value, why } = useAnswer<Accepted>(acceptedBy(mandate));
  if (!value) return <Waiting why={why} />;
  if (!value.total) return <p className="soft">Nothing that it accepted stands now.</p>;
  const shown = isWhole ? value.accepted : value.accepted.slice(0, FIRST);
  const left = value.accepted.length - shown.length;
  return (
    <>
      <ul aria-label={`Accepted under ${mandateName(mandate, title)}`}>
        {shown.map((one) => (
          <Row key={`${one.key}@${one.version}`} row={acceptedRow(one)} />
        ))}
      </ul>
      {left > 0 && (
        <button type="button" className="more" onClick={() => setWhole(true)}>
          {`Show ${left} more`}
        </button>
      )}
      {!left && value.total > shown.length && <p className="soft small">{`${shown.length} of ${value.total.toLocaleString("en-GB")} are shown.`}</p>}
    </>
  );
}

function Part<One>({ name, few, row, first = Infinity, children }: { name: string; few: Few<One> | undefined; row: (one: One) => DayRow; first?: number; children?: ReactNode }) {
  const title = useId();
  const [isWhole, setWhole] = useState(false);
  if (!few?.total) return null;
  const shown = isWhole ? few.list : few.list.slice(0, first);
  const left = few.list.length - shown.length;
  return (
    <section aria-labelledby={title}>
      <h3 id={title}>
        {name}
      </h3>
      <ul data-list="" aria-label={name}>
        {shown.map((one) => {
          const known = row(one);
          return <Row key={known.id} row={known} />;
        })}
      </ul>
      {(left > 0 || children) && (
        <div className="acts">
          {left > 0 && (
            <button type="button" className="more" onClick={() => setWhole(true)}>
              {`Show ${left} more`}
            </button>
          )}
          {children}
        </div>
      )}
      {!left && few.total > few.list.length && <p className="soft small">{`${few.list.length} of ${few.total.toLocaleString("en-GB")} are shown.`}</p>}
    </section>
  );
}

/** All of a row can be pressed. For a screen reader the link has the name alone, and what is beside it comes after. */
function Row({ row }: { row: DayRow }) {
  const { link } = useGoing();
  const way = row.to === undefined ? undefined : link(row.to);
  const at = Date.parse(row.at);
  return (
    <li>
      <Tile look={row.look} />
      <b>
        <a {...(way && { href: way.href, onClick: way.onOpen })} title={[row.about, row.isTimeless && row.at && wholeTime(at)].filter(Boolean).join(", ") || undefined}>
          <bdi>{row.name}</bdi>
        </a>
      </b>
      <span className="x">
        {row.says.map((words, place) => (
          <Fragment key={place}>
            {place > 0 && <br />}
            <bdi>{words}</bdi>
          </Fragment>
        ))}
      </span>
      {/* One piece of text. Two elements would set its letters a little apart. */}
      {!row.isTimeless && (
        <span className="soft r" title={wholeTime(at)}>
          {`${row.by ? `${row.by}, ` : ""}${daysAgo(at, Date.now())}`}
        </span>
      )}
    </li>
  );
}

/** Whoever looked through all of it says so. What waits for them stays. */
function Seen({ upto }: { upto: number }) {
  const space = useSpace();
  const { tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const seen = async () => {
    setSending(true);
    try {
      await space.act("/v1/do/page.seen", { upto }, [TODAY]);
      // The button goes away with the news, and the keyboard would go with it.
      toPage();
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <button type="button" className="more" disabled={isSending} onClick={() => void seen()}>
      I have seen these
    </button>
  );
}

/** What this person changed after their own yes. It is only told, and asks for nothing. */
function OwnChanges({ own }: { own: Few<NeedsYes> | undefined }) {
  const { link } = useGoing();
  const { me } = useSpace();
  const [first] = own?.list ?? [];
  if (!own || !first) return null;
  const to = (one: NeedsYes) => {
    const { to: address, name } = yesRow(one, me.name);
    if (!address) return <bdi>{name}</bdi>;
    const { href, onOpen } = link(address);
    return (
      <a href={href} onClick={onOpen}>
        <bdi>{name}</bdi>
      </a>
    );
  };
  if (own.total === 1) return <p className="own-changes soft small">You changed {to(first)}, which you had approved, and nobody approved the new version.</p>;
  return (
    <details className="own-changes soft small">
      <summary>{`You changed ${many(own.total, "page")} that you had approved, and nobody approved the new versions`}</summary>
      <ul>
        {own.list.map((one) => (
          <li key={one.key}>{to(one)}</li>
        ))}
      </ul>
      {own.total > own.list.length && <p>{`These are the first ${own.list.length}.`}</p>}
    </details>
  );
}
