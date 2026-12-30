import type { ReactNode } from "react";

import type { Journal } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { inOneLine } from "../apart.tsx";
import { Waiting } from "../frame/index.tsx";
import { rowsOf, TONES } from "../journal/index.tsx";
import { useParts } from "../parts.ts";
import { journalOf } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { ago, daysAgo, large } from "../words.ts";
import { withoutWho } from "./made.ts";

/** What it did, learned and asked. It is worked out from what is stored, so nobody writes here. */
export function ItsJournal({ agent }: { agent: string }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { parts, why, more, isAsking } = useParts<Journal>((next) => journalOf(agent, next));
  const rows = rowsOf(parts?.flatMap(({ entries }) => entries) ?? [], me.name, !more);
  const now = Date.now();
  const days = new Map<string, typeof rows>();
  for (const row of rows) {
    const day = daysAgo(Date.parse(row.at), now);
    days.set(day, [...(days.get(day) ?? []), row]);
  }
  const list = (some: typeof rows): ReactNode => (
    <ul className="rows">
      {some.map(({ id, kind, sentence, at, to }) => {
        const { href, onOpen } = link(to);
        return (
          <li key={id}>
            <a className="ln" href={href} onClick={onOpen}>
              <Label tone={TONES[kind]}>{kind}</Label>
              <span className="x">{inOneLine(withoutWho(sentence, agent))}</span>
              <time className="soft r" dateTime={at}>
                {ago(Date.parse(at), now)}
              </time>
            </a>
          </li>
        );
      })}
    </ul>
  );
  return (
    <>
      {!parts ? (
        <Waiting why={why} />
      ) : !rows.length ? (
        <p className="soft">Nothing yet.</p>
      ) : (
        [...days].map(([day, some]) => (
          <section key={day} aria-label={large(day)}>
            <h2>{large(day)}</h2>
            {list(some)}
          </section>
        ))
      )}
      {more && (
        <Button kind="quiet" disabled={isAsking} onClick={more}>
          Show more
        </Button>
      )}
    </>
  );
}
