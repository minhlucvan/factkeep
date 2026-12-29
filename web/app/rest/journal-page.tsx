import { useEffect, useRef } from "react";

import type { Members } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Avatar } from "../../design/controls.tsx";
import { Label } from "../../design/label.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Menu } from "../../design/menu.tsx";
import { Board, Views } from "../../design/views.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { byDay, rowsOf, Said, TONES, type JournalRow } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { MEMBERS } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { ago, isAgent, nameOf, wholeTime } from "../words.ts";
import { useParts } from "./journal-parts.ts";
import "./journal.css";

/** What everyone did, the newest first. Nobody writes here: it is worked out from what is stored. `by` is the only one whose
 * acts are shown. */
export function Journal({ by, isByKind }: { by: string | null; isByKind: boolean }) {
  const { link } = useGoing();
  return (
    <Page look={LOOKS.journal} title="Journal" isWide>
      <div className="coll">
        <p className="soft under">Everything that happened, the newest first</p>
        <Views
          all={[
            { name: "All", sign: "list", isShown: !isByKind, ...link(addressOf(by, false)) },
            { name: "By kind", sign: "board", isShown: isByKind, ...link(addressOf(by, true)) },
          ]}
        >
          <Who by={by} isByKind={isByKind} />
        </Views>
        <Acts key={by} by={by} isByKind={isByKind} />
      </div>
    </Page>
  );
}

const addressOf = (by: string | null, isByKind: boolean): string => {
  const query = new URLSearchParams({ ...(isByKind && { view: "kind" }), ...(by && { by }) });
  return `/journal${query.size ? `?${query}` : ""}`;
};

function Who({ by, isByKind }: { by: string | null; isByKind: boolean }) {
  const { value } = useAnswer<Members>(MEMBERS);
  const { go } = useGoing();
  const { me } = useSpace();
  const called = (name: string) => (name === me.name ? "You" : isAgent(name) ? `${nameOf(name)} (agent)` : nameOf(name));
  const names = [...new Set([...(value?.members.map(({ name }) => name) ?? []), ...(by ? [by] : [])])].sort();
  const items = [{ id: "", name: "Everyone", isChosen: !by }, ...names.map((name) => ({ id: name, name: called(name), isChosen: name === by }))];
  return (
    <Menu
      trigger={
        <button type="button" className="sp" aria-label={by ? `Only ${by === me.name ? "you" : called(by)}. Choose whose acts are shown` : "Filter. Choose whose acts are shown"}>
          {by ? `Only ${by === me.name ? "you" : called(by)}` : "Filter"}
        </button>
      }
      groups={[{ items }]}
      onChoose={(name) => go(addressOf(name || null, isByKind))}
    />
  );
}

function Acts({ by, isByKind }: { by: string | null; isByKind: boolean }) {
  const { me } = useSpace();
  const { parts, why, more, isAsking } = useParts(by);
  const rows = rowsOf(parts?.flatMap(({ entries }) => entries) ?? [], me.name, !more);
  const list = useRef<HTMLDivElement>(null);
  // After a press for more, the keyboard goes on with the first one that is new.
  const from = useRef<number>(undefined);
  useEffect(() => {
    if (from.current === undefined || isAsking) return;
    const lines = list.current?.querySelectorAll("section > ul > li");
    if (!isByKind) lines?.[Math.min(from.current, rows.length - 1)]?.querySelector("a")?.focus({ preventScroll: true });
    from.current = undefined;
  });
  if (!parts) return <Waiting why={why} />;
  if (!rows.length) return <p className="soft">Nobody did anything yet.</p>;
  const lost = parts.reduce((sum, { unreadable = [] }) => sum + unreadable.length, 0);
  return (
    <div ref={list} className="acts-done">
      {isByKind ? (
        <ByKind rows={rows} isWhole={!more} />
      ) : (
        byDay(rows, new Date()).map(({ name, rows }) => (
          <section key={name} aria-label={name}>
            <h2 className="s">{name}</h2>
            <Lines label={`What everyone did, ${name}`}>
              {rows.map((row) => (
                <Act key={row.id} row={row} />
              ))}
            </Lines>
          </section>
        ))
      )}
      {more && (
        <Button
          kind="quiet"
          disabled={isAsking}
          onClick={() => {
            from.current = rows.length;
            more();
          }}
        >
          Show older
        </Button>
      )}
      {lost > 0 && <p className="soft small">{`${lost} ${lost === 1 ? "act" : "acts"} cannot be read.`}</p>}
    </div>
  );
}

/** The same acts, a column for each kind. How many there are is said only when all of them are here. */
function ByKind({ rows, isWhole }: { rows: readonly JournalRow[]; isWhole: boolean }) {
  const { link } = useGoing();
  const kinds = Object.keys(TONES) as JournalRow["kind"][];
  const columns = kinds.map((kind) => {
    const own = rows.filter((row) => row.kind === kind);
    const cards = own.map((row) => ({ id: row.id, look: { ...LOOKS.journal, tone: TONES[kind] }, name: <Said words={row.sentence} />, says: [row.place, ago(Date.parse(row.at), Date.now())].filter(Boolean).join(" · "), ...link(row.to) }));
    return { name: kind, tone: TONES[kind], cards, ...(isWhole && { count: own.length }) };
  });
  return <Board name="What everyone did, by kind" columns={columns} />;
}

function Act({ row }: { row: JournalRow }) {
  const { link } = useGoing();
  const at = Date.parse(row.at);
  const others = row.others.flatMap(({ key, name, to }, place) => {
    const { href, onOpen } = link(to);
    const one = (
      <a key={key} href={href} onClick={onOpen}>
        <bdi>{name}</bdi>
      </a>
    );
    return place ? [", ", one] : [one];
  });
  return (
    <Line
      look={row.who === null ? { sign: "folder", tone: "grey" } : { ...LOOKS.journal, tone: TONES[row.kind] }}
      face={row.who !== null && <Avatar name={nameOf(row.who)} isAgent={isAgent(row.who)} />}
      name={<Said words={row.sentence} />}
      {...link(row.to)}
      beside={
        <>
          {row.kind !== "Did" && <Label tone={TONES[row.kind]}>{row.kind}</Label>}
          {row.place && <span className="soft">{row.place}</span>}
          <time className="soft" dateTime={row.at} title={wholeTime(at)}>
            {ago(at, Date.now())}
          </time>
        </>
      }
      says={
        <>
          {row.says.map((words, place) => (
            <span key={place} className="w">
              <bdi>{words}</bdi>
            </span>
          ))}
          {others.length > 0 && (
            <span className="w soft">
              {others}
              {row.more > 0 && ` and ${row.more} more`}
            </span>
          )}
        </>
      }
    />
  );
}
