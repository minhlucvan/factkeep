import { useCallback, useContext, useEffect, useRef, useState, type DragEvent, type MouseEvent, type ReactNode } from "react";

import type { Column, Held, RowGroup, RowOf } from "../../client/shapes.ts";
import { idOf } from "../../client/which.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Table, type TableColumn } from "../../design/table.tsx";
import { Cover, Tile } from "../../design/tile.tsx";
import { lookOf, toneOf } from "../looks.ts";
import { STANDS, standsOf, waitsWords } from "../tasks/index.tsx";
import { useTelling } from "../using.tsx";
import { ago, askedIn, many, nameOf, placeName, whyOf } from "../words.ts";
import { calledIn, columnOf, held, isChoice, KIND, monthOf, partOf, said, tickWords, isTicked, type Rows } from "./asked.ts";
import { useWayToRow } from "./beside.ts";
import { Cell, Value, Values, type Put } from "./cell.tsx";
import type { Shown } from "./rows.ts";
import { WorkContext, type WorkIn } from "./work-in.ts";

type Own = {
  /** What people call the folder, and where it is. */
  title: string;
  place: string;
  rows: Rows;
  columns: readonly Column[];
  more: Shown["more"];
  isAsking: boolean;
  onPut: Put;
  onEdit: (isOn: boolean) => void;
  heading: (column: Column, inside: ReactNode) => ReactNode;
  onMonth: (month: string) => void;
  /** Stands at the end of each column of a board. */
  foot?: () => ReactNode;
};

/** The pages of a folder as its view has them. */
export function Pages(own: Own) {
  const { rows } = own;
  if (rows.view.layout === "calendar") return <Calendar {...own} />;
  if (rows.view.layout === "board") return <Board {...own} />;
  // A group in which nothing is left goes away here. On a board it stays, because a card can go there.
  const groups = rows.groups.filter(({ count }) => count > 0);
  return groups.map((group) => {
    const isGrouped = rows.groups.length > 1 || group.name !== null;
    const inside = (
      <>
        <Some {...own} group={group} />
        <More {...own} of={group} left={group.count - group.rows.length} />
      </>
    );
    if (!isGrouped) return <div key="all">{inside}</div>;
    return (
      <section key={`${group.name === null} ${group.name}`} className="lst" aria-label={titleOf(own, group.name)}>
        <GroupHead {...own} group={group} />
        {inside}
      </section>
    );
  });
}

const titleOf = ({ rows }: Pick<Own, "rows">, name: string | null): string => {
  const by = columnOf(rows.columns, rows.view.by);
  if (by?.kind === "check" && name !== null) return tickWords(by, name);
  return name === null ? `Without ${by ? calledIn(by) : "a value"}` : said(name, by?.kind ?? "words");
};

function GroupHead({ rows, group: { name, count }, isColored = false }: Pick<Own, "rows"> & { group: RowGroup; isColored?: boolean }) {
  const by = columnOf(rows.columns, rows.view.by);
  const title = titleOf({ rows }, name);
  return (
    <h3>
      {isColored && name !== null && isChoice(by?.kind) ? <Label tone={toneOf(name)}>{title}</Label> : <bdi>{title}</bdi>} <span className="soft">{count.toLocaleString("en-GB")}</span>
    </h3>
  );
}

/** So many the server gives of one group, and so many of each of several. */
const [ONE, SEVERAL] = [100, 50];

function More({ rows: { view, groups }, of, left, more, isAsking }: Pick<Own, "rows" | "more" | "isAsking"> & { of: RowGroup; left: number }) {
  if (!of.next || left <= 0) return null;
  const part = partOf(view) ?? (groups.length === 1 && of.name === null ? ONE : SEVERAL);
  return (
    <Button kind="quiet" disabled={isAsking} onClick={() => more({ group: of.name })}>
      {left > part ? `Show ${part} more of ${left.toLocaleString("en-GB")}` : `Show ${left} more`}
    </Button>
  );
}

function Some(own: Own & { group: RowGroup }) {
  const { rows, group, title } = own;
  if (rows.view.layout === "table") return <AsTable {...own} />;
  if (rows.view.layout === "gallery") {
    return (
      <ul data-list="" className="gal" aria-label={title}>
        {group.rows.map((row) => (
          <Card key={idOf(row)} {...own} row={row} isPicture />
        ))}
      </ul>
    );
  }
  return <AsList {...own} pages={group.rows} />;
}

const lookAt = (row: RowOf) => lookOf(row.key, row);
/** The folders between this one and the page. */
const deeper = (place: string, key: string): string =>
  key
    .slice(place.length + 1)
    .split("/")
    .slice(0, -1)
    .map((one) => placeName(one))
    .join(" / ");

/** How far the work is whose page this is. */
function StateOfWork({ page }: { page: string }) {
  const line = useContext(WorkContext)[page];
  if (!line) return null;
  const { words, tone } = STANDS[standsOf(line)];
  return <Label tone={tone}>{waitsWords(line, askedIn(line) !== undefined) ?? words}</Label>;
}

/** Where a page lies, if it is deeper down, and who approved it. */
function Beside({ place, row: { key, checked } }: { place: string; row: RowOf }) {
  const path = deeper(place, key);
  return (
    <>
      <StateOfWork page={key} />
      {path && (
        <span className="soft">
          in <bdi>{path}</bdi>
        </span>
      )}
      {checked && (
        <span className="soft">
          {checked.look ? (
            <>
              Changed since <bdi>{checked.by ? nameOf(checked.by) : "someone"}</bdi> said yes{checked.no_yes && ", and the newest version has no yes"}
            </>
          ) : (
            <>
              Yes from <bdi>{checked.by ? nameOf(checked.by) : "someone"}</bdi>, <time dateTime={checked.at}>{ago(Date.parse(checked.at), Date.now())}</time>
            </>
          )}
        </span>
      )}
    </>
  );
}

/** The same in a line of a table: the place in a few words, and the yes as a sign that says who gave it, and when. */
export function InShort({ place, row: { key, checked } }: { place: string; row: RowOf }) {
  const path = deeper(place, key);
  const who = checked?.by ? nameOf(checked.by) : "someone";
  const says = checked && (checked.look ? `Changed since ${who} said yes${checked.no_yes ? ", and the newest version has no yes" : ""}` : `Yes from ${who}, ${ago(Date.parse(checked.at), Date.now())}`);
  return (
    <>
      <StateOfWork page={key} />
      {path && <span className="soft deeper" title={`in ${path}`}>{`in ${path}`}</span>}
      {says && (
        <span className={checked.look ? "yes-of moved" : "yes-of"} role="img" aria-label={says} title={says}>
          <Sign name={checked.look ? "clock" : "check"} />
        </span>
      )}
    </>
  );
}

const hasBeside = (place: string, { key, checked }: RowOf, work: WorkIn): boolean => !!checked || work[key] !== undefined || deeper(place, key) !== "";

function AsTable({ title, place, rows, group, columns, onPut, onEdit, heading }: Own & { group: RowGroup }) {
  const wayTo = useWayToRow();
  const work = useContext(WorkContext);
  const columnAt = (id: string) => columns.find((one) => one.id === id);
  return (
    <Table
      name={group.name === null ? title : titleOf({ rows }, group.name)}
      first="Name"
      columns={columns.map((one): TableColumn => ({ id: one.id, name: calledIn(one), sign: KIND[one.kind].sign, isNumber: one.kind === "number", unit: one.unit }))}
      heading={(one, inside) => {
        const column = columnAt(one.id);
        return column ? heading(column, inside) : inside;
      }}
      rows={group.rows.map((row) => ({
        id: idOf(row),
        look: lookAt(row),
        name: <bdi>{row.title}</bdi>,
        ...(hasBeside(place, row, work) && { says: <InShort place={place} row={row} /> }),
        href: wayTo(row).href,
        cells: Object.fromEntries(columns.map((column) => [column.id, <Cell key={column.id} row={row} column={column} writes={rows.writes} onPut={onPut} onEdit={onEdit} />])),
      }))}
      onOpen={(id, event) => {
        const row = group.rows.find((one) => idOf(one) === id);
        if (row) wayTo(row).onOpen(event);
      }}
    />
  );
}

/** What stands before a value outside of a table. A number alone could be anything, and words mostly say what they are. */
const nameBefore = (column: Column): string | undefined => (column.kind === "number" ? calledIn(column) : undefined);

/** The values of a page in a card or a line, without what its group says already. */
function valuesOf({ rows, columns }: Pick<Own, "rows" | "columns">, row: RowOf): { column: Column; held: Held | undefined; value: ReactNode }[] {
  const by = columnOf(rows.columns, rows.view.by);
  return columns.flatMap((column) => {
    const value = held(row.fields, column.name);
    if (column === by || said(value, column.kind) === "") return [];
    return [{ column, held: value, value: <Value value={value} kind={column.kind} /> }];
  });
}

/** Pages with nothing but their names. */
export function Plain({ title, rows }: { title: string; rows: readonly RowOf[] }) {
  const wayTo = useWayToRow();
  if (!rows.length) return null;
  return (
    <Lines label={title}>
      {rows.map((row) => (
        <Line key={row.key} look={lookAt(row)} name={<bdi>{row.title}</bdi>} {...wayTo(row)} />
      ))}
    </Lines>
  );
}

/** So many values stand in a line. All of them stand on the page. */
const IN_A_LINE = 3;

function AsList(own: Own & { pages: readonly RowOf[] }) {
  const { title, place, pages, rows, columns } = own;
  // What is ticked stands at the end of the line, in words, and nobody has to wonder to what the tick belongs.
  const tick = columns.find(({ kind }) => kind === "check");
  const isAsked = tick !== undefined && tick !== columnOf(rows.columns, rows.view.by);
  const wayTo = useWayToRow();
  return (
    <Lines label={title}>
      {pages.map((row) => (
        <Line
          key={idOf(row)}
          look={lookAt(row)}
          name={<bdi>{row.title}</bdi>}
          {...wayTo(row)}
          beside={
            <>
              {valuesOf(own, row)
                .filter(({ column }) => column.kind !== "check")
                .slice(0, IN_A_LINE)
                .map(({ column, value }) => (
                  <span key={column.id} className="soft" title={calledIn(column)}>
                    {nameBefore(column) && `${nameBefore(column)}\u00a0`}
                    {value}
                  </span>
                ))}
              <Beside place={place} row={row} />
              {tick && (isAsked || isTicked(held(row.fields, tick.name))) && (
                <span className="soft e">
                  <span className={isTicked(held(row.fields, tick.name)) ? undefined : "todo"}>{tickWords(tick, held(row.fields, tick.name))}</span>
                </span>
              )}
            </>
          }
          {...(row.about && { says: <span className="w">{row.about}</span> })}
        />
      ))}
    </Lines>
  );
}

type CardOwn = Own & { row: RowOf; isPicture?: boolean; takesKeyboard?: boolean; onTaken?: () => void; onDrag?: (event: DragEvent) => void; onDragEnd?: () => void; children?: ReactNode };

function Card({ row, isPicture = false, takesKeyboard = false, onTaken, onDrag, onDragEnd, children, ...own }: CardOwn) {
  const work = useContext(WorkContext);
  const wayTo = useWayToRow();
  const go = useRef<HTMLAnchorElement>(null);
  useEffect(() => {
    if (!takesKeyboard) return;
    go.current?.focus({ preventScroll: true });
    onTaken?.();
  }, [takesKeyboard, onTaken]);
  const values = valuesOf(own, row);
  const inside = (
    <>
      <b>
        {!isPicture && <Tile look={lookAt(row)} />}
        <a ref={go} {...linked(wayTo(row))}>
          <bdi>{row.title}</bdi>
        </a>
      </b>
      {children}
      {values.length > 0 && (
        <div>
          <Values all={values.map(({ column, held: value }) => ({ value, kind: column.kind, name: nameBefore(column) }))} />
        </div>
      )}
      {hasBeside(own.place, row, work) && (
        <div className="folder-beside">
          <Beside place={own.place} row={row} />
        </div>
      )}
    </>
  );
  return (
    <li className="card" draggable={!!onDrag} onDragStart={onDrag} onDragEnd={onDragEnd}>
      {isPicture ? (
        <>
          <Cover look={lookAt(row)} />
          <section>{inside}</section>
        </>
      ) : (
        inside
      )}
    </li>
  );
}
const linked = ({ href, onOpen }: { href: string; onOpen: (event: MouseEvent) => void }) => ({ href, onClick: onOpen, draggable: false });

/** A column for each value. A card goes to another one with the mouse, or with the menu on it. That changes the value, and
 * the page stays where it is. */
function Board(own: Own) {
  const { rows, onPut } = own;
  const { tell } = useTelling();
  const [dragged, setDragged] = useState<{ row: RowOf; from: string | null }>();
  const [over, setOver] = useState<number>();
  /** The card that was moved, until it is in its new column. After that it takes the keyboard from nobody. */
  const [moved, setMoved] = useState<{ id: string; from: string | null }>();
  const arrived = useCallback(() => setMoved(undefined), []);
  const by = columnOf(rows.columns, rows.view.by);
  if (!by) return <p className="soft">A board needs a property with a few values. Press the name of the view and choose one below “Group by”.</p>;
  // A page with several values stands in several columns, so moving it would say too little.
  const canMove = rows.writes && by.kind !== "many";
  const move = (row: RowOf, from: string | null, to: string | null) => {
    if (from === to) return;
    setMoved({ id: idOf(row), from });
    onPut(row, by, held(row.fields, by.name) ?? null, to).catch((error: unknown) => {
      setMoved(undefined);
      tell(whyOf(error));
    });
  };
  // A page goes to one that is not drawn with the menu on its card.
  const columns = rows.groups.map((group, at) => ({ group, at })).filter(({ group }) => group.name !== null || group.count > 0);
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="board" role="region" aria-label={own.title} tabIndex={0}>
      {columns.map(({ group, at }) => (
        <section
          key={`${group.name === null} ${group.name}`}
          className={over === at ? "bcol over" : "bcol"}
          aria-label={titleOf(own, group.name)}
          onDragOver={(event) => {
            if (!dragged) return;
            event.preventDefault();
            setOver(at);
          }}
          onDragLeave={() => setOver(undefined)}
          onDrop={(event) => {
            event.preventDefault();
            if (dragged) move(dragged.row, dragged.from, group.name);
            setDragged(undefined);
            setOver(undefined);
          }}
        >
          <GroupHead {...own} group={group} isColored />
          <ul data-list="">
            {group.rows.map((row) => (
              <Card
                key={idOf(row)}
                {...own}
                row={row}
                takesKeyboard={moved?.id === idOf(row)}
                {...(moved?.from !== group.name && { onTaken: arrived })}
                {...(canMove &&
                  row.opens && {
                    onDrag: (event: DragEvent) => {
                      event.dataTransfer.setData("text/plain", row.title);
                      setDragged({ row, from: group.name });
                    },
                    onDragEnd: () => {
                      setDragged(undefined);
                      setOver(undefined);
                    },
                  })}
              >
                {canMove && row.opens && (
                  <Menu
                    trigger={<SignButton sign="more" name={`Move ${row.title}`} />}
                    groups={[{ name: "Move to", items: rows.groups.map(({ name }, id) => ({ id: String(id), name: titleOf(own, name), isChosen: name === group.name, isLeading: name !== group.name })) }]}
                    onChoose={(id) => move(row, group.name, rows.groups[Number(id)]?.name ?? null)}
                  />
                )}
              </Card>
            ))}
          </ul>
          <More {...own} of={group} left={group.count - group.rows.length} />
          {own.foot?.()}
        </section>
      ))}
    </div>
  );
}

const thisMonth = (): string => {
  const now = new Date();
  return `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`;
};

function Calendar(own: Own) {
  const { rows, more, isAsking, onMonth } = own;
  const wayTo = useWayToRow();
  const kind = columnOf(rows.columns, rows.view.by)?.kind;
  if (kind !== "date" && kind !== "date_time") return <p className="soft">A calendar needs a property that holds days. Press the name of the view and choose one below “Day”.</p>;
  const month = monthOf(rows.month ?? thisMonth());
  const without = rows.groups.find(({ name }) => name === null);
  return (
    <>
      <div className="calh">
        <h2 role="status">{month.name}</h2>
        <button type="button" aria-label="Month before" onClick={() => onMonth(month.last)}>
          ‹
        </button>
        <button type="button" onClick={() => onMonth(thisMonth())}>
          Today
        </button>
        <button type="button" aria-label="Month after" onClick={() => onMonth(month.next)}>
          ›
        </button>
      </div>
      <div className="cal" role="list" aria-label={month.name}>
        {["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((name) => (
          <div key={name} className="h" aria-hidden="true">
            {name}
          </div>
        ))}
        {Array.from({ length: month.before }, (_, at) => (
          <div key={`before ${at}`} className="out" aria-hidden="true" />
        ))}
        {month.days.map(({ day, number, week }) => {
          // A value can also hold an hour, so one day can have several groups.
          const groups = rows.groups.filter(({ name }) => name?.slice(0, 10) === day);
          const further = groups.find(({ next }) => next);
          const left = groups.reduce((sum, { count, rows: { length } }) => sum + count - length, 0);
          return (
            <div key={day} role="listitem">
              <span className="unseen">{week} </span>
              {number}
              {groups
                .flatMap((group) => group.rows)
                .map((row) => (
                  <a key={idOf(row)} title={row.title} {...linked(wayTo(row))}>
                    <bdi>{row.title}</bdi>
                  </a>
                ))}
              {further && left > 0 && (
                <button type="button" className="soft" disabled={isAsking} onClick={() => more({ group: further.name })}>
                  {`and ${left.toLocaleString("en-GB")} more`}
                </button>
              )}
            </div>
          );
        })}
      </div>
      {without && without.count > 0 && (
        <section className="lst" aria-label={titleOf(own, null)}>
          <GroupHead {...own} group={without} />
          <AsList {...own} pages={without.rows} />
          <More {...own} of={without} left={without.count - without.rows.length} />
        </section>
      )}
    </>
  );
}

/** Pages of which nobody can say whether the view has them. They are no answer, and nobody may miss them. */
export function Unclear(own: Own) {
  const { unclear } = own.rows;
  if (!unclear?.count) return null;
  return (
    <section className="lst" aria-label="Not clear">
      <h3>
        Not clear <span className="soft">{unclear.count.toLocaleString("en-GB")}</span>
      </h3>
      <p className="soft small">{`${many(unclear.count, "page")} cannot be compared, because a value there does not fit its property.`}</p>
      <AsList {...own} pages={unclear.rows} />
      {unclear.next && (
        <Button kind="quiet" disabled={own.isAsking} onClick={() => own.more("unclear")}>
          Show more
        </Button>
      )}
    </section>
  );
}
