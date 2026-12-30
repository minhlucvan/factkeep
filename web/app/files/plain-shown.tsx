import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import type { LookedCell } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Gone, New } from "../comparing/index.tsx";
import { useSpace } from "../using.tsx";
import { many, sentence, whyOf } from "../words.ts";
import { isMarked } from "./grid.ts";
import { apartIn, cellsOf, linesFrom, LONGEST, partOf, rowsIn, separatorIn, textIn, type Line } from "./plain.ts";
import { whyUnopened } from "./says.ts";
import { Grid } from "./shown.tsx";

type Lies = { name: string; version: number; path?: string };
type Own = {
  at: Lies;
  size: number;
  /** What its name says that it is. `source` is the text of a web page, below the page itself. */
  as: "text" | "table" | "any" | "source";
  since?: number | null | undefined;
  aim?: string | undefined;
  isOther?: boolean;
  onRead?: (() => void) | undefined;
  onTold?: (() => void) | undefined;
  onHidden?: (() => void) | undefined;
};

/** The largest text that the server takes apart too. */
const LARGEST = 8 << 20;
/** So many cells or lines come at once. */
const CELLS = 5_000;
const LINES = 2_000;

type Came = { text: string; isGuessed?: true };
type Read = { now?: Came | undefined; was?: Came | undefined; why?: string };

/** A file of plain text: its lines, or its table. It is read here, and nothing in it ever becomes more than words. */
export function Plain(own: Own) {
  // Another version begins anew: nothing of an older one may stay while someone says yes to this one.
  return <Look key={JSON.stringify([own.at, own.since])} {...own} />;
}

function Look({ at: { name, version, path }, size, as, since, aim, isOther = false, onRead, onTold, onHidden }: Own) {
  const space = useSpace();
  const isTooLarge = size > LARGEST;
  const [read, setRead] = useState<Read | undefined>(isTooLarge ? {} : undefined);
  useEffect(() => {
    if (isTooLarge) return;
    let isOver = false;
    const textOf = async (version: number): Promise<Came | undefined> => {
      const file = await space.file(name, version, path);
      return file.size > LARGEST ? undefined : textIn(new Uint8Array(await file.arrayBuffer()), as !== "any");
    };
    // Without the older one there is nothing to compare with, and the file can still be read.
    Promise.all([textOf(version), since ? textOf(since).catch(() => undefined) : undefined]).then(
      ([now, was]) => !isOver && setRead({ now, was }),
      (error: unknown) => !isOver && setRead({ why: sentence(whyOf(error)) }),
    );
    return () => {
      isOver = true;
    };
  }, [space, name, version, path, since, as, isTooLarge]);
  const now = read?.now;
  const isTold = now !== undefined && read?.was !== undefined;
  const isHidden = read !== undefined && !now && !read.why;
  useEffect(() => {
    if (isHidden) onHidden?.();
    if (now || isHidden) onRead?.();
    if (isTold) onTold?.();
    // It is told once, and each of them is a new one with each drawing.
  }, [now, isHidden, isTold]);
  if (!read) return <p className="soft">Opening…</p>;
  if (read.why) return <p role="alert">{read.why}</p>;
  if (!now) return <p role="alert">{whyUnopened(isTooLarge ? "too_large" : undefined)}</p>;
  return (
    <div className="file-shown">
      {now.isGuessed && <p className="soft small">This file does not say how its letters are written. Some of them may be wrong here.</p>}
      {since ? !read.was && <p role="status">{`Nobody can tell here what changed since version ${since}.`}</p> : null}
      <Words now={now.text} was={read.was?.text} as={as} since={since} isOther={isOther} aim={aim} />
    </div>
  );
}

function Words({ now, was, as, since, isOther, aim }: { now: string; was: string | undefined; as: Own["as"]; since: number | null | undefined; isOther: boolean; aim: string | undefined }) {
  const table = useMemo(() => {
    if (as !== "table") return undefined;
    const rows = rowsIn(now, separatorIn(now));
    const before = was === undefined ? undefined : rowsIn(was, separatorIn(was));
    return rows && (was === undefined || before) ? { rows, cells: cellsOf(rows, before) } : undefined;
  }, [now, was, as]);
  const lines = useMemo(() => (table ? [] : linesFrom(now, was)), [table, now, was]);
  const changed = table ? table.cells.filter(isMarked).length : lines.filter(({ change }) => change).length;
  const says = was === undefined || !since ? undefined : changed ? `${many(changed, "change")} since version ${since}.` : isOther ? "Saved again, without a change that you can see." : `No change since version ${since}.`;
  // Of a web page only what changed in its source is news. The page itself stands above.
  if (as === "source" && !changed) return says ? <p className="soft small">{says}</p> : null;
  return (
    <>
      {says && <p className="soft small">{says}</p>}
      {as === "table" && !table && <p className="soft small">The quotes in this file do not fit, so it stands here as text and not as a table.</p>}
      {table ? <Table {...table} aim={aim} /> : now || was ? <Text lines={lines} aim={aim} /> : <p className="soft">This file is empty.</p>}
    </>
  );
}

function Table({ rows, cells, aim }: { rows: readonly (readonly string[])[]; cells: readonly LookedCell[]; aim: string | undefined }) {
  const [parts, setParts] = useState(1);
  // Whole rows, so that nobody takes half of one for all of it.
  const all = useMemo(() => {
    const counts = new Map<number, number>();
    for (const { row } of cells) counts.set(row, (counts.get(row) ?? 0) + 1);
    return [...counts];
  }, [cells]);
  const upto = partOf(all, parts, ([, count]) => count, CELLS);
  const last = all[upto - 1]?.[0] ?? 0;
  const isAll = upto === all.length;
  const here = useMemo(() => (isAll ? cells : cells.filter(({ row }) => row <= last)), [cells, isAll, last]);
  if (!cells.length) return <p className="soft">This table is empty.</p>;
  return (
    <>
      <Grid sheet="Table" cells={here} aim={aim} />
      {!isAll && <More name="Rows" here={last} all={Math.max(rows.length, all.at(-1)![0])} left={cells.filter((cell) => cell.row > last && isMarked(cell)).length} onMore={() => setParts(parts + 1)} />}
    </>
  );
}

function Text({ lines, aim }: { lines: readonly Line[]; aim: string | undefined }) {
  const wanted = Number(/^line (\d+)$/.exec(aim ?? "")?.[1] ?? 0);
  /** Where that line stands among those that are gone. */
  const [at] = useState(() => {
    let line = 0;
    return wanted ? lines.findIndex(({ now }) => now !== undefined && ++line === wanted) : -1;
  });
  const sizeOf = ({ now = "", was = "" }: Line) => 1 + Math.min(now.length + was.length, 2 * LONGEST) / 100;
  const [parts, setParts] = useState(() => {
    let parts = 1;
    while (at >= partOf(lines, parts, sizeOf, LINES)) parts++;
    return parts;
  });
  const upto = partOf(lines, parts, sizeOf, LINES);
  const here = upto === lines.length ? lines : lines.slice(0, upto);
  const count = (all: readonly Line[]) => all.reduce((sum, { now }) => sum + (now === undefined ? 0 : 1), 0);
  return (
    <>
      <Lines lines={here} at={at} />
      {upto < lines.length && <More name="Lines" here={count(here)} all={count(lines)} left={lines.slice(upto).filter(({ change }) => change).length} onMore={() => setParts(parts + 1)} />}
    </>
  );
}

/** How much of it stands above, and what is further down. */
export const More = ({ name, here, all, left, onMore }: { name: "Rows" | "Lines"; here: number; all: number; left: number; onMore: () => void }) => (
  <p>
    {`${name} 1 to ${here.toLocaleString("en-GB")} of ${all.toLocaleString("en-GB")}.${left ? ` ${many(left, "change")} further down.` : ""} `}
    <Button onClick={onMore}>Show more</Button>
  </p>
);

/** The lines as they are. One that is wider than the page goes on below. */
export function Lines({ lines, at = -1 }: { lines: readonly Line[]; /** The one to begin at. */ at?: number }) {
  const all = useRef<HTMLPreElement>(null);
  useEffect(() => {
    if (at >= 0) all.current?.children[at]?.scrollIntoView({ block: "center" });
  }, [at]);
  return (
    <pre ref={all} className="plain" tabIndex={0} aria-label="Text">
      {lines.map((line, place) => (
        <span key={place} {...(place === at && { "aria-current": "location" as const })}>
          <OneLine line={line} />
          {"\n"}
        </span>
      ))}
    </pre>
  );
}

function OneLine({ line }: { line: Line }): ReactNode {
  if (line.change === "gone") return <Gone says="gone">{seen(line.was)}</Gone>;
  if (line.change === "new") return <New says="new">{seen(line.now)}</New>;
  if (line.change !== "changed") return seen(line.now);
  const { before, was, now, after } = apartIn(line.was, line.now);
  // In a very long line the change itself is what has to be in sight.
  const isLong = line.now.length > LONGEST;
  return (
    <>
      {isLong && before.length > AROUND ? `…${seen(before.slice(-AROUND))}` : seen(before)}
      {was && <Gone says="was">{seen(was)}</Gone>}
      {now && <New says="now">{seen(now)}</New>}
      {isLong && after.length > AROUND ? `${seen(after.slice(0, AROUND))}…` : seen(after)}
    </>
  );
}
const AROUND = 200;

/** Signs that show nothing, or turn the order of the letters around them, have their number here. */
const UNSEEN = /[\u0001-\u0008\u000B\u000D-\u001F\u202A-\u202E\u2066-\u2069]/g;
const seen = (words: string): string => {
  const cut = words.length > LONGEST ? `${words.slice(0, LONGEST)}…` : words;
  return cut.replace(UNSEEN, (sign) => `[U+${sign.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}]`);
};
