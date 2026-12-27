import { useId, useState, type ReactNode } from "react";

import type { Accepted, Beginning as Space, Few, MandateDay, NeedsYes, Today as Answer } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { BEGINNING, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, many, whyOf, wholeTime } from "../words.ts";
import { askRow, mandateName, mandateSays, newsRow, sampleRow, yesRow, type DayRow } from "./rows.ts";
import "./today.css";

const day = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" });
/** So much news stands there before a press. What waits for this person is never behind one. */
const FIRST = 5;

/** What a person looks at first: what needs their yes, what agents ask, and what is new since they looked. */
export function Today() {
  const { me } = useSpace();
  const { value, why } = useAnswer<Answer>(TODAY);
  const decides = me.role === "approve" || me.role === "manage";
  const task = useGoing().link("/new");
  return (
    <Page look={LOOKS.today} title="Today">
      <div className="day">
        <div className="day-top">
          <p className="soft">{day.format(new Date())}</p>
          {decides && (
            <a className="soft" href={task.href} onClick={task.onOpen}>
              New task
            </a>
          )}
        </div>
        {decides && <Beginning />}
        {value ? <Parts day={value} decides={decides} /> : <Waiting why={why} />}
      </div>
    </Page>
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

function Parts({ day: { stopped, mandates = [], sample = [], yes, own, questions, news, upto, unreadable = [] }, decides }: { day: Answer; decides: boolean }) {
  const { me } = useSpace();
  const isCalm = !(decides && (stopped?.total || yes?.total)) && !questions?.total && !news?.total;
  return (
    <>
      {decides && <Part name="Left to you by a mandate" few={stopped} row={(one) => yesRow(one, me.name)} />}
      {decides && <Part name="Needs your yes" few={yes} row={(one) => yesRow(one, me.name)} />}
      <OwnChanges own={own} />
      <Part name="Questions for you" few={questions} row={(one) => askRow(one, me.name)} />
      <Mandates all={mandates} />
      {decides && <Part name="Accepted, to look at if you like" few={{ list: sample, total: sample.length, complete: true }} row={sampleRow} first={FIRST} />}
      <Part name="New since you last looked" few={news} row={(one) => newsRow(one, me.name)} first={FIRST}>
        <Seen upto={upto} />
      </Part>
      {isCalm && <p className="calm">Nothing new, and nothing waits for you.</p>}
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
      <h2 id={title}>Accepted by mandates</h2>
      {all.map((one) => (
        <Mandate key={one.mandate} one={one} />
      ))}
    </section>
  );
}

function Mandate({ one }: { one: MandateDay }) {
  const [isOpen, setOpen] = useState(false);
  return (
    <details className="mandate" onToggle={({ currentTarget }) => setOpen(currentTarget.open)}>
      <summary>
        <b>{mandateName(one.mandate)}</b> <span className="soft">{mandateSays(one).join(". ")}</span>
      </summary>
      {isOpen && <AllAccepted mandate={one.mandate} />}
    </details>
  );
}

function AllAccepted({ mandate }: { mandate: string }) {
  const { value, why } = useAnswer<Accepted>(`/v1/accepted?mandate=${encodeURIComponent(mandate)}`);
  if (!value) return <Waiting why={why} />;
  if (!value.total) return <p className="soft">Nothing that it accepted stands now.</p>;
  return (
    <Lines label={`Accepted under ${mandateName(mandate)}`}>
      {value.accepted.map((one) => (
        <Row key={`${one.key}@${one.version}`} row={sampleRow({ ...one, mandate })} />
      ))}
    </Lines>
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
      <h2 id={title}>{name}</h2>
      <Lines label={name}>
        {shown.map((one) => {
          const known = row(one);
          return <Row key={known.id} row={known} />;
        })}
      </Lines>
      {(left > 0 || children) && (
        <div className="day-acts">
          {left > 0 && (
            <Button kind="quiet" onClick={() => setWhole(true)}>
              {`Show ${left} more`}
            </Button>
          )}
          {children}
        </div>
      )}
      {!left && few.total > few.list.length && <p className="soft small">{`${few.list.length} of ${few.total.toLocaleString("en-GB")} are shown.`}</p>}
    </section>
  );
}

function Row({ row }: { row: DayRow }) {
  const { link } = useGoing();
  const at = Date.parse(row.at);
  // The name of an agent stands beside its question, however long that is, so the task goes under it.
  const what = (
    <span className={row.by ? "what under" : "what"}>
      {row.says.map((words, place) => (
        <bdi key={place}>{words}</bdi>
      ))}
    </span>
  );
  return (
    <Line
      look={row.look}
      name={<bdi>{row.name}</bdi>}
      {...link(row.to)}
      beside={
        <>
          {!row.by && what}
          <span className="soft when">
            {row.by && `${row.by}, `}
            <time dateTime={row.at} title={wholeTime(at)}>
              {ago(at, Date.now())}
            </time>
          </span>
          {row.by && what}
        </>
      }
    />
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
      document.getElementById("main")?.focus({ preventScroll: true });
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <Button kind="quiet" disabled={isSending} onClick={() => void seen()}>
      I have seen these
    </Button>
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
