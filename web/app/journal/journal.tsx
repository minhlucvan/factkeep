import { useEffect, useRef } from "react";

import type { Members } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Menu } from "../../design/menu.tsx";
import type { Look } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { MEMBERS } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { ago, isAgent, nameOf, wholeTime } from "../words.ts";
import { rowsOf, type JournalRow, type Words } from "./entries.ts";
import { useParts } from "./parts.ts";
import "./journal.css";

const TONES = { Did: "grey", Learned: "green", "Not sure": "yellow" } as const satisfies Record<JournalRow["kind"], Look["tone"]>;

/** What everyone did, the newest first. Nobody writes here: it is worked out from what is stored. `by` is the only one whose
 * acts are shown. */
export function Journal({ by }: { by: string | null }) {
  return (
    <Page look={LOOKS.journal} title="Journal" isWide>
      <div className="journal-bar">
        <Who by={by} />
      </div>
      <Acts key={by} by={by} />
    </Page>
  );
}

function Who({ by }: { by: string | null }) {
  const { value } = useAnswer<Members>(MEMBERS);
  const { go } = useGoing();
  const { me } = useSpace();
  const called = (name: string) => (name === me.name ? "You" : isAgent(name) ? `${nameOf(name)} (agent)` : nameOf(name));
  const names = [...new Set([...(value?.members.map(({ name }) => name) ?? []), ...(by ? [by] : [])])].sort();
  const items = [{ id: "", name: "Everyone", isChosen: !by }, ...names.map((name) => ({ id: name, name: called(name), isChosen: name === by }))];
  return (
    <Menu
      trigger={
        <Button kind="quiet" aria-label={by ? `Only ${by === me.name ? "you" : called(by)}. Choose whose acts are shown` : "Filter. Choose whose acts are shown"}>
          {by ? `Only ${by === me.name ? "you" : called(by)}` : "Filter"}
        </Button>
      }
      groups={[{ items }]}
      onChoose={(name) => go(`/journal${name && `?${new URLSearchParams({ by: name })}`}`)}
    />
  );
}

function Acts({ by }: { by: string | null }) {
  const { me } = useSpace();
  const { parts, why, more, isAsking } = useParts(by);
  const rows = rowsOf(parts?.flatMap(({ entries }) => entries) ?? [], me.name, !more);
  const list = useRef<HTMLDivElement>(null);
  // After a press for more, the keyboard goes on with the first one that is new.
  const from = useRef<number>(undefined);
  useEffect(() => {
    if (from.current === undefined || isAsking) return;
    const lines = list.current?.querySelector("ul")?.children;
    lines?.[Math.min(from.current, rows.length - 1)]?.querySelector("a")?.focus({ preventScroll: true });
    from.current = undefined;
  });
  if (!parts) return <Waiting why={why} />;
  if (!rows.length) return <p className="soft">Nobody did anything yet.</p>;
  const lost = parts.reduce((sum, { unreadable = [] }) => sum + unreadable.length, 0);
  return (
    <div ref={list} className="acts-done">
      <Lines label="What everyone did, the newest first">
        {rows.map((row) => (
          <Act key={row.id} row={row} />
        ))}
      </Lines>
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

export function Act({ row }: { row: JournalRow }) {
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
      look={{ ...LOOKS.journal, tone: TONES[row.kind] }}
      name={<Said words={row.sentence} />}
      {...link(row.to)}
      beside={
        <>
          <Label tone={TONES[row.kind]}>{row.kind}</Label>
          {row.place && <span className="soft">{row.place}</span>}
          <time className="soft" dateTime={row.at} title={wholeTime(at)}>
            {ago(at, Date.now())}
          </time>
        </>
      }
      says={
        <>
          {row.says.map((words, place) => (
            <p key={place} className="small">
              <bdi>{words}</bdi>
            </p>
          ))}
          {others.length > 0 && (
            <p className="soft small">
              {others}
              {row.more > 0 && ` and ${row.more} more`}
            </p>
          )}
        </>
      }
    />
  );
}

function Said({ words }: { words: Words }) {
  return words.map((part, at) => (typeof part === "string" ? part : <bdi key={at}>{part.own}</bdi>));
}
