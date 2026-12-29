import { Fragment, useId, useState, type ReactNode } from "react";

import type { Accepted, Beginning as Space, Few, MandateDay, MyTasks, NeedsYes, PageAt, TaskLine, Today as Answer, WaitingOne } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { isSign, Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, useRecentPages, Waiting } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { whoDid } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { useAll } from "../parts.ts";
import { acceptedBy, BEGINNING, myTasks, oneWaiting, stepsWith, TODAY } from "../questions.ts";
import { NewWork } from "../tasks/giving.tsx";
import { TaskItem } from "../tasks/item.tsx";
import { useTaskActs } from "../tasks/moving.ts";
import { useNames } from "../tasks/names.ts";
import { TaskWindow } from "../tasks/window.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWatching } from "../using.tsx";
import { daysAgo, isUnknown, mandateAddress, mandateName, many, nameOf, wholeTime, whyOf } from "../words.ts";
import { allThatWaits, changeInShort, dayId, daysFrom, doneToday, greeting, isElsewhere, tasksOn, type Day, type OneThing } from "./going.ts";
import { Review } from "./review.tsx";
import { acceptedRow, mandateSays, needed, newsRow, oncePerPage, pageOfSteps, sampleRow, yesRow, type DayRow } from "./rows.ts";
import { useRowOf } from "./thing.ts";
import "../tasks/tasks.css";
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
  const { things, total, isReady } = useThings(value, decides);
  const [chosen, setChosen] = useState<string>();
  const now = new Date();
  const days = daysFrom(now);
  const shown = days.find(({ id }) => id === chosen) ?? days[0]!;
  const isToday = shown.id === days[0]?.id;
  const start = query.get("go");
  const mine = useAnswer<MyTasks>(myTasks(dayId(now)));
  if (start !== null) return value && isReady ? <Review things={things} total={total} start={start} /> : <Page look={LOOKS.today} title="Today"><Waiting why={why} /></Page>;
  return (
    <Page look={LOOKS.today} title={isToday ? greeting(now.getHours(), nameOf(me.name)) : shown.id === days[1]?.id ? "Tomorrow" : (shown.long.split(" ")[0] ?? "")} short="Today">
      <div className="today">
        <p className="soft">{shown.long}</p>
        <Week days={days} at={shown.id} hasDot={(id) => (id === days[0]?.id ? total > 0 : mine.value !== undefined && tasksOn(mine.value, id).length > 0)} onChoose={setChosen} />
        {isToday ? (
          <>
            {decides && <Beginning />}
            {value && isReady ? <Waits things={things} total={total} decides={decides} /> : <Waiting why={why} />}
            {!isUnknown(mine.why) && <YourDay mine={mine.value} why={mine.why} />}
            {value && <Rest day={value} decides={decides} />}
            <Recent />
          </>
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
  const steps = (few?.list ?? []).flatMap((one) => ("run" in one ? [] : (pageOfSteps(one) ?? []))).map(stepsWith);
  useWatching(steps);
  const told = (question: string) => answers.read(question);
  if (!day || !few) return { things: [], total: 0, isReady: false };
  const pageWith = (id: string) => (told(stepsWith(id)).answer?.value as { page: PageAt } | undefined)?.page.key;
  const once = oncePerPage(few, pageWith);
  const isReady = steps.every((question) => told(question).answer !== undefined || told(question).why !== undefined);
  return { things: allThatWaits(day, decides, once), total: once.total + (decides ? (day.stopped?.total ?? 0) : 0) + (day.questions?.total ?? 0), isReady };
}

/** Seven days. A dot says that something waits on that day, or ends on it. */
function Week({ days, at, hasDot, onChoose }: { days: readonly Day[]; at: string; hasDot: (id: string) => boolean; onChoose: (id: string) => void }) {
  return (
    <div className="week" role="group" aria-label="Days">
      {days.map(({ id, short, number, long }, place) => (
        <button key={id} type="button" aria-pressed={id === at} aria-label={`${long}${hasDot(id) ? (place ? ", a task ends" : ", something waits") : ""}`} className={place ? undefined : "now"} onClick={() => onChoose(id)}>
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
function Waits({ things, total, decides }: { things: readonly OneThing[]; total: number; decides: boolean }) {
  const { link } = useGoing();
  const { values } = useAll<WaitingOne>(things.slice(0, SHORT).flatMap((thing) => (thing.is === "yes" && decides && !isElsewhere(thing.one) ? [oneWaiting(thing.id)] : [])));
  const [first] = things;
  const start = first && link(`/today?go=${encodeURIComponent(first.id)}`);
  const left = total - things.length;
  return (
    <Section
      name={total ? `${total.toLocaleString("en-GB")} ${total === 1 ? "thing waits" : "things wait"} for you` : "Nothing waits for you"}
      side={
        start && (
          <a className="button main" href={start.href} onClick={start.onOpen}>
            {total === 1 ? "Look at it" : "Go through them"}
          </a>
        )
      }
    >
      {total ? (
        <ul className="rows" aria-label="What waits for you">
          {things.map((thing) => (
            <OneRow key={thing.id} thing={thing} known={values.find(({ key }) => key === thing.id)} />
          ))}
        </ul>
      ) : (
        <p className="soft">Your agents ask when they need you.</p>
      )}
      {left > 0 && <p className="soft small">{`${left.toLocaleString("en-GB")} more come when these are done.`}</p>}
    </Section>
  );
}

function OneRow({ thing, known }: { thing: OneThing; known: WaitingOne | undefined }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { name, look, who, says } = useRowOf(thing);
  const { href, onOpen } = link(`/today?go=${encodeURIComponent(thing.id)}`);
  const at = Date.parse(thing.at);
  const change = known && changeInShort(known);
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
          <bdi>{change ? `${whoDid(who, me.name)}, ${change}` : says}</bdi>
        </small>
      </div>
      {thing.tag && <Label tone={thing.is === "ask" ? "blue" : "orange"}>{thing.tag}</Label>}
      <time className="soft r" dateTime={thing.at} title={wholeTime(at)}>
        {daysAgo(at, Date.now())}
      </time>
    </li>
  );
}

/** The tasks of this person. What ends this week stands open, and the rest is one press away. */
function YourDay({ mine, why }: { mine: MyTasks | undefined; why: unknown }) {
  const { this_week = [], this_week_total = 0, later = [], later_total = 0, asked = [], asked_total = 0, done = [] } = mine ?? {};
  const today = doneToday(done, new Date());
  return (
    <Section name="Your day" side={<NewWork isQuiet />}>
      {!mine ? (
        <Waiting why={why} />
      ) : (
        <TaskGroup
          groups={[
            { name: "This week", lines: [...this_week, ...today], total: this_week_total + today.length, none: "Nothing planned for this week.", isOpen: true },
            { name: "Coming up", lines: later, total: later_total, isUnfolded: !this_week.length },
            { name: "You asked others", lines: asked, total: asked_total },
          ]}
        />
      )}
    </Section>
  );
}

function OneDay({ mine, why, day }: { mine: MyTasks | undefined; why: unknown; day: string }) {
  const lines = mine ? tasksOn(mine, day) : [];
  return (
    <Section name="Your tasks" side={<NewWork isQuiet />}>
      {mine ? <TaskGroup groups={[{ name: "Tasks that end on this day", lines, total: lines.length, none: "Nothing ends on this day.", isOpen: true }]} /> : <Waiting why={why} />}
    </Section>
  );
}

type Group = { name: string; lines: readonly TaskLine[]; total: number; none?: string; isOpen?: boolean; isUnfolded?: boolean };
function TaskGroup({ groups }: { groups: readonly Group[] }) {
  const acts = useTaskActs();
  const [open, setOpen] = useState<string>();
  const called = useNames(groups.flatMap(({ lines }) => lines.flatMap(({ page, made = [] }) => [...(page ? [page] : []), ...made.map(({ key }) => key)])));
  const list = ({ name, lines, total }: Group) => (
    <>
      <ul className="tls" aria-label={name}>
        {lines.map((line) => (
          <TaskItem key={line.key} line={line} called={called} acts={acts} onOpen={({ key }) => setOpen(key)} />
        ))}
      </ul>
      {total > lines.length && <p className="soft small">{`${lines.length} of ${total.toLocaleString("en-GB")} are shown. The others stand in Tasks.`}</p>}
    </>
  );
  return (
    <>
      {groups.map((group) =>
        group.isOpen ? (
          <Fragment key={group.name}>{group.lines.length ? list(group) : <p className="soft">{group.none}</p>}</Fragment>
        ) : group.lines.length ? (
          <details key={group.name} className="more-tasks" open={group.isUnfolded}>
            <summary>
              {group.name} <span className="soft">{group.total.toLocaleString("en-GB")}</span>
            </summary>
            {list(group)}
          </details>
        ) : null,
      )}
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
    </>
  );
}

/** What went on without this person. */
function Rest({ day, decides }: { day: Answer; decides: boolean }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { mandates = [], sample = [], own, news, upto, unreadable = [] } = day;
  const all = link("/journal");
  const isEmpty = !mandates.length && !(decides && sample.length) && !news?.total && !own?.total;
  return (
    <Section
      name="Went without you"
      side={
        <a className="soft" href={all.href} onClick={all.onOpen}>
          Everything
        </a>
      }
    >
      <div className="news">
        <Mandates all={mandates} />
        {decides && <Part name="Picked by chance, so that you see how it goes" few={{ list: sample, total: sample.length, complete: true }} row={sampleRow} first={FIRST} />}
        <Part name="New since you last looked" few={news} row={(one) => newsRow(one, me.name)} first={FIRST}>
          <Seen upto={upto} />
        </Part>
        <OwnChanges own={own} />
        {isEmpty && <p className="soft">Nothing new.</p>}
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
  if (!value?.is_new || value.folders?.some(({ approved, pages }) => approved && pages > 0)) return null;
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
      <ul aria-label={name}>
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
        <a {...(way && { href: way.href, onClick: way.onOpen })} title={[row.about, row.isTimeless && wholeTime(at)].filter(Boolean).join(", ") || undefined}>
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
