import { useId, useState, type ReactNode } from "react";

import type { Shown, ShownColumn, ShownRow, ShownValue, ViewLook } from "../../client/views.ts";
import { Label } from "../../design/label.tsx";
import { Line as OneLine, Lines } from "../../design/line.tsx";
import { Table as Pages } from "../../design/table.tsx";
import { Cover } from "../../design/tile.tsx";
import { Board as Columns } from "../../design/views.tsx";
import { isChoice, KIND, monthOf } from "../folder/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { To } from "../link.tsx";
import { lookOf, toneOf } from "../looks.ts";
import { useGoing } from "../using.tsx";
import { HtmlFrame } from "../trusted/index.tsx";
import { nameOf } from "../words.ts";
import { InView } from "./view.tsx";
import { amountOf, lineOf, numberWords, scaleOf } from "./values.ts";

/** A value where it stands alone or in a cell. A cell says no unit, because its column does. */
function Value({ value, column, isCell = false }: { value: ShownValue | undefined; column?: ShownColumn | undefined; isCell?: boolean }) {
  const { words = [], leads = [], why } = value ?? {};
  // The sign alone is quiet, and the reason is there for the mouse and for a screen reader.
  if (!words.length) return why ? <span className="soft" role="img" aria-label={why} title={why}>–</span> : null;
  if (isChoice(column?.type)) return <span className="several">{words.map((word) => <Label key={word} tone={toneOf(word)}><bdi>{word}</bdi></Label>)}</span>;
  if (leads.some(Boolean)) {
    return words.map((word, at) => (
      <bdi key={at}>
        {at > 0 && ", "}
        {leads[at] ? <To to={pageAddress(leads[at])}>{word}</To> : word}
      </bdi>
    ));
  }
  if (column?.type === "who") return <bdi>{words.map(nameOf).join(", ")}</bdi>;
  return <bdi>{lineOf(isCell ? { words } : { words, ...(value?.unit && { unit: value.unit }) }, isCell ? { type: column?.type ?? "words" } : column)}</bdi>;
}

type Own = { it: Shown };
const nameIn = ({ cells: [first] }: ShownRow, columns: readonly ShownColumn[] = []): string => (first && lineOf(first, columns[0])) || "Without a name";
const lookIn = ({ page = "", icon, color }: ShownRow) => lookOf(page, { ...(icon && { icon }), ...(color && { color }) });
/** What a row says beside its name. A number alone could be anything, so it has its name. */
const besideOf = ({ cells }: ShownRow, columns: readonly ShownColumn[] = []): string =>
  cells.slice(1).flatMap((value, at) => { const column = columns[at + 1]; const words = lineOf(value, column); return words ? [column?.type === "number" ? `${column.name}\u00a0${words}` : words] : []; }).join(" · ");

function OneNumber({ it: { value, label } }: Own) {
  return (
    <p className="v-number">
      <b>{value?.words?.length ? lineOf(value, { type: /^-?\d+(\.\d+)?$/.test(value.words[0] ?? "") ? "number" : "date" }) : <span title={value?.why}>–</span>}</b>
      {label && <span>{label}</span>}
      {!value?.words?.length && value?.why && <span className="soft">{value.why}</span>}
    </p>
  );
}

function Table({ it: { label, columns = [], rows = [] } }: Own) {
  const { link } = useGoing();
  const [first, ...others] = columns;
  if (!first) return null;
  const all = others.map((column, at) => ({ id: String(at + 1), name: column.name, sign: KIND[column.type].sign, isNumber: column.type === "number", unit: column.unit }));
  const cellsOf = (row: ShownRow) => Object.fromEntries(others.map((column, at) => [String(at + 1), <span key={at} className="told"><Value value={row.cells[at + 1]} column={column} isCell /></span>]));
  if (rows.every(({ page }) => page)) {
    return <Pages name={label ?? first.name} first={first.name} columns={all} rows={rows.map((row, at) => ({ id: String(at), look: lookIn(row), name: <bdi>{nameIn(row, columns)}</bdi>, href: link(pageAddress(row.page ?? "")).href, cells: cellsOf(row) }))} onOpen={(id, event) => link(pageAddress(rows[Number(id)]?.page ?? "")).onOpen(event)} />;
  }
  return <Groups name={label ?? first.name} columns={columns} rows={rows} />;
}

/** Rows that are no pages, such as one for each supplier. It is also what stands behind a chart, for whoever cannot see it. */
function Groups({ name, columns, rows, isUnseen = false }: { name: string; columns: readonly ShownColumn[]; rows: readonly ShownRow[]; isUnseen?: boolean }) {
  return (
    <div className={isUnseen ? "unseen" : "tw2"} role="region" aria-label={name} tabIndex={isUnseen ? undefined : 0}>
      <table className="grid2">
        <thead>
          <tr>{columns.map(({ name: called, unit }) => <th key={called} scope="col"><span>{called}{unit && <small className="soft">{unit}</small>}</span></th>)}</tr>
        </thead>
        <tbody>
          {rows.map((row, at) => (
            <tr key={at}>{columns.map((column, place) => { const cell = <span className="told"><Value value={row.cells[place]} column={column} isCell /></span>; return place === 0 ? <th key={place} scope="row">{cell}</th> : <td key={place} className={column.type === "number" ? "num" : undefined}>{cell}</td>; })}</tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Board({ it: { label, columns = [], rows = [], groups = [] } }: Own) {
  const { link } = useGoing();
  const cards = (group: number) => rows.flatMap((row, at) => (row.group === group ? [{ id: String(at), look: lookIn(row), name: nameIn(row, columns), says: besideOf(row, columns), ...link(pageAddress(row.page ?? "")) }] : []));
  return <Columns name={label ?? "Board"} columns={groups.map((name, at) => { const inIt = cards(at); return { name, tone: toneOf(name), count: inIt.length, cards: inIt }; })} />;
}

function Cards({ it: { label, columns = [], rows = [] } }: Own) {
  return (
    <ul className="gal" aria-label={label}>
      {rows.map((row, at) => (
        <li key={at} className="card">
          <Cover look={lookIn(row)} />
          <section>
            <b>{row.page ? <To to={pageAddress(row.page)}>{nameIn(row, columns)}</To> : nameIn(row, columns)}</b>
            <div>{besideOf(row, columns)}</div>
          </section>
        </li>
      ))}
    </ul>
  );
}

function List({ it: { label, columns = [], rows = [] } }: Own) {
  const { link } = useGoing();
  return (
    <Lines label={label ?? "List"}>
      {rows.map((row, at) => <OneLine key={at} look={lookIn(row)} name={<bdi>{nameIn(row, columns)}</bdi>} beside={<span className="e soft">{besideOf(row, columns)}</span>} {...link(pageAddress(row.page ?? ""))} />)}
    </Lines>
  );
}

function Calendar({ it: { columns = [], rows = [], by = 1 } }: Own) {
  const dayIn = (row: ShownRow) => row.cells[by]?.words?.[0] ?? "";
  const [shown, setShown] = useState(() => new Date().toLocaleDateString("sv").slice(0, 7));
  const month = monthOf(shown);
  return (
    <>
      <div className="calh">
        <h4 role="status">{month.name}</h4>
        <button type="button" aria-label="Month before" onClick={() => setShown(month.last)}>‹</button>
        <button type="button" aria-label="Month after" onClick={() => setShown(month.next)}>›</button>
      </div>
      <div className="cal" role="list" aria-label={month.name}>
        {["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((name) => <div key={name} className="h" aria-hidden="true">{name}</div>)}
        {Array.from({ length: month.before }, (_, at) => <div key={`before ${at}`} className="out" aria-hidden="true" />)}
        {month.days.map(({ day, number, week }) => (
          <div key={day} role="listitem">
            <span className="unseen">{week} </span>
            {number}
            {rows.filter((row) => dayIn(row).startsWith(day)).map((row, at) => <To key={at} to={pageAddress(row.page ?? "")}>{nameIn(row, columns)}</To>)}
          </div>
        ))}
      </div>
    </>
  );
}

/** One bar for each row, from one line of nought. What has no value has no bar, and says why. */
function Bars({ it: { label, columns = [], rows = [], mark } }: Own) {
  const at = columns.findLastIndex(({ type }) => type === "number");
  const limit = amountOf(mark);
  const scale = scaleOf([...rows.flatMap((row) => amountOf(row.cells[at]) ?? []), ...(limit === undefined ? [] : [limit])]);
  const zero = scale(0);
  return (
    <ul className="v-bars" aria-label={label ?? columns[at]?.name}>
      {rows.map((row, place) => {
        const amount = amountOf(row.cells[at]);
        const end = amount === undefined ? zero : scale(amount);
        const says = `${nameIn(row, columns)}: ${amount === undefined ? (row.cells[at]?.why ?? "nothing") : lineOf(row.cells[at] ?? {}, columns[at])}`;
        return (
          <li key={place} title={says}>
            <span className="n">{row.page ? <To to={pageAddress(row.page)}>{nameIn(row, columns)}</To> : <Value value={row.cells[0]} column={columns[0]} />}</span>
            <span className="b" aria-hidden="true">
              {amount !== undefined && <i className={amount < 0 ? "less" : undefined} style={{ insetInlineStart: `${Math.min(zero, end)}%`, width: `${Math.abs(end - zero)}%` }} />}
              {limit !== undefined && <u style={{ insetInlineStart: `${scale(limit)}%` }} />}
            </span>
            <span className="num">{amount === undefined ? <Value value={row.cells[at]} /> : lineOf(row.cells[at] ?? {}, columns[at])}</span>
          </li>
        );
      })}
      {mark && limit !== undefined && <li className="soft"><span className="n" /><span className="b limit"><em style={{ insetInlineStart: `${scale(limit)}%` }}>{lineOf(mark, { type: "number" })}</em></span><span /></li>}
    </ul>
  );
}

const [WIDE, HIGH] = [640, 180];

/** How something went, day by day. Where nobody knows a value the line has a gap, and it is never drawn as nought. */
function Line({ it: { label, columns = [], rows = [], by = 0, mark } }: Own) {
  const [near, setNear] = useState<number>();
  const id = useId();
  const at = columns.findIndex(({ type }, place) => type === "number" && place !== by);
  const amounts = rows.map((row) => amountOf(row.cells[at]));
  const limit = amountOf(mark);
  const known = [...amounts.flatMap((one) => one ?? []), ...(limit === undefined ? [] : [limit])];
  if (!known.length) return <p className="soft">Nothing here</p>;
  // A line shows how it went and not how much it is, so nought may be outside. The two numbers at the side say what is drawn.
  const [least, most] = [Math.min(...known), Math.max(...known)];
  const y = (amount: number) => (most === least ? HIGH / 2 : HIGH - 8 - ((amount - least) / (most - least)) * (HIGH - 16));
  const x = (place: number) => (rows.length < 2 ? WIDE / 2 : 4 + (place / (rows.length - 1)) * (WIDE - 8));
  const pieces: string[] = [];
  amounts.forEach((amount, place) => { if (amount !== undefined) pieces.push(`${place > 0 && amounts[place - 1] !== undefined ? "L" : "M"}${x(place)} ${y(amount)}`); });
  const wayOf = (place: number) => lineOf(rows[place]?.cells[by] ?? {}, columns[by]);
  const says = (place: number) => { const cell = rows[place]?.cells[at]; return `${wayOf(place)}: ${amounts[place] === undefined ? (cell?.why ?? "nothing known") : lineOf(cell ?? {}, columns[at])}`; };
  const shown = near ?? amounts.findLastIndex((one) => one !== undefined);
  const move = (by_: number) => setNear(Math.max(0, Math.min(rows.length - 1, shown + by_)));
  return (
    <figure className="v-line" aria-labelledby={id}>
      <figcaption id={id} className="soft" aria-live="polite">{says(shown)}</figcaption>
      <div className="p">
        <span className="y num soft" aria-hidden="true"><i>{numberWords(String(most))}</i>{least !== most && <i>{numberWords(String(least))}</i>}</span>
        <div className="plot"><svg viewBox={`0 0 ${WIDE} ${HIGH}`} preserveAspectRatio="none" role="img" aria-label={label ?? columns[at]?.name} tabIndex={0} onKeyDown={({ key }) => { if (key === "ArrowLeft") move(-1); if (key === "ArrowRight") move(1); }} onPointerLeave={() => setNear(undefined)} onPointerMove={({ clientX, currentTarget }) => { const box = currentTarget.getBoundingClientRect(); setNear(Math.max(0, Math.min(rows.length - 1, Math.round(((clientX - box.left) / box.width) * (rows.length - 1))))); }}>
          <path className="ground" d={`M0 ${HIGH - 8}H${WIDE}M0 8H${WIDE}`} />
          {limit !== undefined && <path className="limit" d={`M0 ${y(limit)}H${WIDE}`} />}
          {near !== undefined && <path className="here" d={`M${x(near)} 0V${HIGH}`} />}
          <path className="way" d={pieces.join("")} />
          {/* A point of no length with round ends stays round, however wide the chart is drawn. */}
          {amounts.map((amount, place) => amount !== undefined && (place === shown || (amounts[place - 1] === undefined && amounts[place + 1] === undefined)) && <path key={place} className="dot" d={`M${x(place)} ${y(amount)}h0`} />)}
        </svg>{mark && limit !== undefined && <em style={{ top: `${(y(limit) / HIGH) * 100}%` }}>{lineOf(mark, { type: "number", ...(columns[at]?.unit && { unit: columns[at].unit }) })}</em>}</div>
        <span className="x soft" aria-hidden="true"><i>{wayOf(0)}</i>{rows.length > 1 && <i>{wayOf(rows.length - 1)}</i>}</span>
      </div>
      <Groups name={label ?? "The same as a table"} columns={columns} rows={rows} isUnseen />
    </figure>
  );
}

function Progress({ it: { label, value, of } }: Own) {
  const [part, whole] = [amountOf(value), amountOf(of)];
  const percent = part === undefined || !whole || whole < 0 ? undefined : (part / whole) * 100;
  const number = { type: "number" } as const;
  return (
    <div className="v-part">
      <p>{label && <span>{label}</span>}<span className="num">{value?.words?.length ? lineOf(value, number) : <Value value={value} />}{of?.words?.length ? ` of ${lineOf(of, number)}` : ""}</span></p>
      {percent !== undefined && <div role="progressbar" aria-label={label ?? "Progress"} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(Math.min(100, Math.max(0, percent)))}><i style={{ width: `${Math.min(100, Math.max(0, percent))}%` }} /></div>}
    </div>
  );
}

const LOOKS: Record<Exclude<ViewLook, "view" | "columns" | "stack" | "text" | "html">, (own: Own) => ReactNode> = { number: OneNumber, table: Table, board: Board, cards: Cards, list: List, calendar: Calendar, bars: Bars, line: Line, progress: Progress };
/** A label of its own stands beside these, and above all others. */
const HAS_LABEL: readonly ViewLook[] = ["number", "progress"];
const HAS_ROWS: readonly ViewLook[] = ["table", "cards", "list", "bars"];

type Drawing = Own & {
  rest?: Shown | undefined;
  onMore?: (() => void) | undefined;
  /** The view that this look stands in, for a page in HTML. */
  view?: { key: string; version: number } | undefined;
  /** Whether it is a view of a past day, where scripts stay off unless the viewer trusted them for themselves. */
  past?: boolean | undefined;
};

const HtmlLook = ({ it: { file, label }, view, past = false }: { it: Shown; view: Drawing["view"]; past?: boolean }) =>
  !file ? (
    <p className="soft">This page in HTML has no file.</p>
  ) : !view ? (
    <p className="soft">This page in HTML can be seen when the view is saved.</p>
  ) : (
    <HtmlFrame at={{ name: view.key, version: view.version, path: file }} kind="view" title={label ?? "The view"} past={past} />
  );

/** One thing of a view. `rest` is the same with all its rows, and stands here only after somebody pressed for it. */
export function OneLook({ it, rest, onMore, view, past = false }: Drawing) {
  const [isWhole, setWhole] = useState(false);
  const inside = () => it.in?.map((one, at) => <OneLook key={at} it={one} rest={rest?.in?.[at]} onMore={onMore} view={view} past={past} />);
  if (it.look === "columns") return <div className="v-columns">{inside()}</div>;
  if (it.look === "stack") return <div className="v-stack">{inside()}</div>;
  if (it.look === "view") return it.view ? <InView it={it.view} rest={rest?.view} onMore={onMore} /> : null;
  if (it.look === "html") return <HtmlLook it={it} view={view} past={past} />;
  const Drawn = it.look === "text" ? undefined : LOOKS[it.look];
  // The view can have changed since. Then what came is of something else.
  const now = isWhole && rest?.look === it.look ? rest : it;
  const isEmpty = HAS_ROWS.includes(now.look) && !now.rows?.length;
  const more = now.more ? `and ${now.more.toLocaleString("en-GB")} more` : undefined;
  return (
    <div className="v-one">
      {now.label && !HAS_LABEL.includes(now.look) && <h4>{now.label}</h4>}
      {isEmpty ? <p className="soft">Nothing here</p> : Drawn ? <Drawn it={now} /> : <p>{now.text}</p>}
      {(more || !!now.notes?.length) && (
        <div className="v-foot">
          {more && (onMore && !isWhole ? <button type="button" onClick={() => { setWhole(true); onMore(); }}>{more}</button> : <span>{more}</span>)}
          {now.notes?.map(({ words, page }) => <span key={words}>{page ? <To to={pageAddress(page)}>{words}</To> : words}</span>)}
        </div>
      )}
    </div>
  );
}
