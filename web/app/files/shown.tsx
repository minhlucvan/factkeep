import { createContext, use, useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";

import type { FileLook, LookedCell, LookedParagraph } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Gone, New } from "../comparing/index.tsx";
import { columnName, isMarked, linesOf, nextChanged, step, whatOf, type Spot } from "./grid.ts";
import { notShown, othersIn, piecesOf, type InCell } from "./says.ts";

const spotOf = ({ row, column }: Spot): string => `${row}.${column}`;

/** One sheet, as far as it is here. The arrows go from cell to cell, and the line above says all that is known of one. */
export function Grid({ sheet, cells, aim }: { sheet: string; cells: readonly LookedCell[]; /** The address of the cell to begin at. */ aim?: string | undefined }) {
  const id = useId();
  const table = useRef<HTMLTableElement>(null);
  const [spot, setSpot] = useState<Spot | undefined>(() => cells.find(({ at }) => at === aim));
  const { rows, columns, at } = useMemo(() => ({ rows: linesOf(cells.map(({ row }) => row)), columns: linesOf(cells.map(({ column }) => column)), at: new Map(cells.map((cell) => [spotOf(cell), cell])) }), [cells]);
  const start = useRef(spot);
  useEffect(() => {
    if (start.current) document.getElementById(`${id}${spotOf(start.current)}`)?.scrollIntoView({ block: "center", inline: "nearest" });
  }, [id]);
  if (!cells.length) return <p className="soft">This sheet is empty.</p>;
  const idOf = (spot: Spot) => `${id}${spotOf(spot)}`;
  const go = (to: Spot) => {
    setSpot(to);
    document.getElementById(idOf(to))?.scrollIntoView({ block: "nearest", inline: "nearest" });
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const to = spot ? step(spot, event.key, rows, columns) : event.key.startsWith("Arrow") ? { row: rows[0]!, column: columns[0]! } : undefined;
    if (!to) return;
    event.preventDefault();
    go(to);
  };
  const here = spot && at.get(spotOf(spot));
  const next = nextChanged(cells, spot);
  return (
    <>
      <p className="sheet-line" role="status">
        {spot ? (
          <>
            <b>
              {columnName(spot.column)}
              {spot.row}
            </b>{" "}
            <bdi>{here ? whatOf(here) : "Empty"}</bdi>
            {here?.cut && "…"}
          </>
        ) : null}
        {next && (
          <Button
            kind="quiet"
            onClick={() => {
              go(next);
              table.current?.focus({ preventScroll: true });
            }}
          >
            Next change
          </Button>
        )}
      </p>
      <div className="sheet">
        <table ref={table} role="grid" aria-label={sheet} tabIndex={0} aria-activedescendant={spot && idOf(spot)} onKeyDown={onKeyDown}>
          <thead>
            <tr>
              <td />
              {columns.map((column) => (
                <th key={column} scope="col">
                  {columnName(column)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row}>
                <th scope="row">{row}</th>
                {columns.map((column) => {
                  const cell = at.get(spotOf({ row, column }));
                  return (
                    <td key={column} id={idOf({ row, column })} aria-selected={spot?.row === row && spot.column === column} data-value={cell?.is_value} data-changed={cell && isMarked(cell)} onClick={() => setSpot({ row, column })}>
                      {cell && <InSheet cell={cell} />}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

function InSheet({ cell }: { cell: LookedCell }) {
  const { shows, formula, change, was, was_formula, cut } = cell;
  const now = change === "gone" ? undefined : (shows ?? (formula !== undefined ? `=${formula}` : undefined));
  if (!isMarked(cell)) return <><bdi>{now}</bdi>{cut && "…"}</>;
  const before = was ?? (was_formula !== undefined ? `=${was_formula}` : undefined);
  // Another formula with the same result is a change that the sheet alone does not show.
  const isHidden = before === now;
  return (
    <>
      {before !== undefined && !isHidden && <Gone says="was"><bdi>{before}</bdi></Gone>} {now !== undefined && <New says={isHidden ? "another formula" : "now"}><bdi>{now}</bdi></New>}
      {cut && "…"}
    </>
  );
}

const LABEL: Partial<Record<LookedParagraph["area"], string>> = { header: "Above each page", footer: "Below each page", footnotes: "Notes at the foot", endnotes: "Notes at the end", slide_notes: "Notes for the speaker" };

/** A text or the slides in words, in their order. With `isPart` the rest is not here yet. */
export function Simple({ paragraphs, slides = [], isPart = false, aim }: { paragraphs: readonly LookedParagraph[]; slides?: NonNullable<FileLook["slides"]>; isPart?: boolean; /** The place to begin at. */ aim?: string | undefined }) {
  return (
    <AimContext value={paragraphs.find(({ at, change }) => at === aim && change !== "gone")}>
      <Drawn paragraphs={paragraphs} slides={slides} isPart={isPart} />
    </AimContext>
  );
}
const AimContext = createContext<LookedParagraph | undefined>(undefined);

function Drawn({ paragraphs, slides, isPart }: { paragraphs: readonly LookedParagraph[]; slides: NonNullable<FileLook["slides"]>; isPart: boolean }) {
  const parts: { slide?: number | undefined; area: LookedParagraph["area"]; all: LookedParagraph[] }[] = [];
  for (const one of paragraphs) {
    const last = parts.at(-1);
    if (last?.area === one.area && last.slide === one.slide) last.all.push(one);
    else parts.push({ slide: one.slide, area: one.area, all: [one] });
  }
  if (!slides.length) return parts.map((part, at) => <Part key={at} {...part} />);
  const upto = parts.at(-1)?.slide ?? 0;
  // Words of a slide that is gone have its number in the older version, which can be behind the last one of now.
  const gone = [...new Set(parts.flatMap(({ slide }) => (slide !== undefined && !slides.some(({ number }) => number === slide) ? [slide] : [])))];
  const all = [...slides.filter(({ number }) => !isPart || number <= upto).map((one) => ({ hidden: false, ...one, isGone: false })), ...gone.map((number) => ({ number, hidden: false, isGone: true }))];
  return all.map(({ number, hidden, isGone }) => (
    <section key={number} className="slide" aria-label={`Slide ${number}`}>
      <p className="soft small">
        Slide {number}
        {isGone ? ", gone" : hidden && ", hidden"}
      </p>
      {parts.filter(({ slide }) => slide === number).map((part, at) => (
        <Part key={at} {...part} />
      ))}
    </section>
  ));
}

function Part({ area, all }: { area: LookedParagraph["area"]; all: LookedParagraph[] }) {
  const label = LABEL[area];
  const drawn = piecesOf(all).map((piece, at) => ("one" in piece ? <Paragraph key={at} one={piece.one} /> : <TableIn key={at} rows={piece.rows} />));
  if (!label) return drawn;
  return (
    <section className="beside-text" aria-label={label}>
      <p className="soft small">{label}</p>
      {drawn}
    </section>
  );
}

const HEADINGS = ["h2", "h3", "h4", "h5", "h6"] as const;
function Paragraph({ one }: { one: LookedParagraph }) {
  const Tag = one.level ? HEADINGS[Math.min(one.level, HEADINGS.length) - 1]! : "p";
  return (
    <Tag>
      <WordsOf one={one} />
    </Tag>
  );
}

function WordsOf({ one }: { one: LookedParagraph }): ReactNode {
  const isAim = use(AimContext) === one;
  const here = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (isAim) here.current?.scrollIntoView({ block: "center" });
  }, [isAim]);
  return isAim ? <span ref={here} aria-current="location"><Marked one={one} /></span> : <Marked one={one} />;
}

function Marked({ one: { shows, was, change, cut } }: { one: LookedParagraph }): ReactNode {
  const more = cut && "…";
  if (!change || change === "follows") return <><bdi>{shows}</bdi>{more}</>;
  return (
    <>
      {change !== "new" && was !== undefined && <Gone says="was"><bdi>{was}</bdi></Gone>} {shows !== undefined && <New says="now"><bdi>{shows}</bdi></New>}
      {more}
    </>
  );
}

const TableIn = ({ rows }: { rows: InCell[][] }) => (
  <div className="in-text" role="region" aria-label="Table" tabIndex={0}>
    <table>
      <tbody>
        {rows.map((cells, at) => {
          const width = Math.max(...rows.flat().map(({ column }) => column));
          // An empty cell is not told, so its place is kept.
          return (
            <tr key={at}>
              {Array.from({ length: width }, (_, column) => (
                <td key={column}>
                  {cells
                    .find((cell) => cell.column === column + 1)
                    ?.all.map((one, at) => (
                      <p key={at}>
                        <WordsOf one={one} />
                      </p>
                    ))}
                </td>
              ))}
            </tr>
          );
        })}
      </tbody>
    </table>
  </div>
);

/** What the file has and nobody sees here. What is said by its place in the file alone is one press away. */
export function Missing({ file }: { file: Pick<FileLook, "not_shown"> }) {
  const [says, others] = [notShown(file), othersIn(file)];
  if (!says) return null;
  if (!others.length) return <p role="status">{says}</p>;
  return (
    <details className="missing">
      <summary>{says}</summary>
      <ul className="soft small">
        {others.map((part) => (
          <li key={part}>
            <bdi>{part}</bdi>
          </li>
        ))}
      </ul>
    </details>
  );
}
