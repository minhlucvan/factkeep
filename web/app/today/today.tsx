import { Fragment, useId, useState, type ReactNode } from "react";

import type { Accepted, Beginning as Space, Few, MandateDay, NeedsYes, PageAt, Today as Answer } from "../../client/shapes.ts";
import { Tile } from "../../design/tile.tsx";
import { Adds, Page, PageMenu, Star, Versions, Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { StoppedThemselves, useStopped } from "../harness/index.ts";
import { LOOKS } from "../looks.ts";
import { acceptedBy, BEGINNING, stepsWith, TODAY } from "../questions.ts";
import { toPage } from "../heights.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWatching } from "../using.tsx";
import { daysAgo, mandateAddress, mandateName, many, wholeTime, whyOf } from "../words.ts";
import { usePlace } from "../place.ts";
import { acceptedRow, askRow, isCalm, mandateSays, mineRow, needed, newsRow, oncePerPage, pageOfSteps, sampleRow, yesRow, type Both, type DayRow } from "./rows.ts";
import "./today.css";

const day = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" });
/** "Sunday 27 December". Some browsers put a comma in it. */
const today = () => day.format(new Date()).replace(",", "");
/** So much news stands there before a press. What waits for this person is never behind one. */
const FIRST = 5;

/** What a person looks at first: what needs their yes, what agents ask, and what is new since they looked. */
export function Today() {
  const { me } = useSpace();
  const { value, why } = useAnswer<Answer>(TODAY);
  const decides = me.role === "approve" || me.role === "manage";
  const { tell } = useTelling();
  const notYet = () => tell(NOT_YET);
  return (
    <Page look={LOOKS.today} title="Today" tools={<Tools place={`${me.name}/today`} />} adds={<Adds onCover={notYet} onProperty={notYet} />}>
      <div id="doc">
        <div className="tiptap">
          <div className="news">
            <p className="soft">{today()}</p>
            {decides && <Beginning />}
            {value ? <Parts day={value} decides={decides} /> : <Waiting why={why} />}
          </div>
        </div>
      </div>
    </Page>
  );
}

/** What a person chose for their Today stands in a page of theirs, which begins with the first change. The server cannot
 * make that page yet, so these say so. */
const NOT_YET = "The server cannot keep that for Today yet.";
function Tools({ place }: { place: string }) {
  const { tell } = useTelling();
  return (
    <>
      <Star place={place} none={NOT_YET} />
      <Versions place={place} addressOf={(version) => pageAddress(place, version)} none="Nobody has changed this page." />
      <PageMenu look={{}} onLook={() => tell(NOT_YET)} />
    </>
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

function Parts({ day, decides }: { day: Answer; decides: boolean }) {
  const { me, answers } = useSpace();
  const needs = needed(day, decides);
  const stoppedAgents = useStopped();
  useWatching(needs.list.flatMap((one) => ("run" in one ? [] : (pageOfSteps(one) ?? []))).map(stepsWith));
  const pageWith = (id: string) => (answers.read(stepsWith(id)).answer?.value as { page: PageAt } | undefined)?.page.key;
  const { stopped, mandates = [], sample = [], own, questions, news, upto, unreadable = [] } = day;
  return (
    <>
      {decides && <Part name="Agents may not do this alone" few={stopped} row={(one) => yesRow(one, me.name)} />}
      <Part name="Needs your yes" few={oncePerPage(needs, pageWith)} row={(one) => ("run" in one ? mineRow(one) : yesRow(one, me.name))} draw={(one) => !("run" in one) && pageOfSteps(one) !== undefined && <StepsRow key={one.key} one={one} />} />
      <StoppedThemselves all={stoppedAgents} />
      <OwnChanges own={own} />
      <Part name="Questions for you" few={questions} row={(one) => askRow(one, me.name)} />
      <Mandates all={mandates} />
      {decides && <Part name="Done without asking: a few to check" few={{ list: sample, total: sample.length, complete: true }} row={sampleRow} first={FIRST} />}
      <Part name="New since you last looked" few={news} row={(one) => newsRow(one, me.name)} first={FIRST}>
        <Seen upto={upto} />
      </Part>
      {isCalm(day, decides) && !stoppedAgents.length && <p className="calm">Nothing new, and nothing waits for you.</p>}
      {unreadable.length > 0 && <p className="soft small calm">{`${unreadable.length} of what belongs here cannot be read.`}</p>}
    </>
  );
}

/** What was approved ahead of time did this. Each line opens all that it accepted. */
function Mandates({ all }: { all: MandateDay[] }) {
  const title = useId();
  if (!all.length) return null;
  return (
    <section aria-labelledby={title}>
      <h3 id={title} aria-level={2}>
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

function Part<One>({ name, few, row, draw, first = Infinity, children }: { name: string; few: Few<One> | undefined; row: (one: One) => DayRow; draw?: (one: One) => ReactNode; first?: number; children?: ReactNode }) {
  const title = useId();
  const [isWhole, setWhole] = useState(false);
  if (!few?.total) return null;
  const shown = isWhole ? few.list : few.list.slice(0, first);
  const left = few.list.length - shown.length;
  return (
    <section aria-labelledby={title}>
      {/* It is the second level of the page, and the third in the design. */}
      <h3 id={title} aria-level={2}>
        {name}
      </h3>
      <ul aria-label={name}>
        {shown.map((one) => {
          const own = draw?.(one);
          if (own) return own;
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

/** The server names steps by the id of their page, so where that stands is asked for. */
function StepsRow({ one }: { one: Both }) {
  const { me } = useSpace();
  const { value, why } = useAnswer<{ page: PageAt }>(stepsWith(pageOfSteps(one) ?? ""));
  const key = value?.page.key;
  const { one: listed, isKnown, why: whyNoPlace } = usePlace(key ?? null);
  // A row that looks another way a moment later would move under whoever wants to press it.
  if ((key === undefined && why === undefined) || (key !== undefined && !isKnown && whyNoPlace === undefined)) return null;
  return <Row row={yesRow(key && listed?.page ? { ...one, looks: { [key]: listed.page } } : one, me.name, key)} />;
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
