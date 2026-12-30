import type { ReactNode } from "react";

import type { TaskLine } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Avatar } from "../../design/controls.tsx";
import { Sign } from "../../design/signs.tsx";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { useGoing, useSpace } from "../using.tsx";
import { asksIn, isAgent, nameOf, plainTitle } from "../words.ts";
import { StateMenu } from "./choosing.tsx";
import { ticked, type TaskActs } from "./moving.ts";
import { dayName, doerName, doerOf, isHeld, isUnnamed, mayMove, movesOf, STANDS, standsOf, underOf, waitsFor, waitsWords, whereIs } from "./people.ts";
import { Written } from "./words.tsx";

type Own = {
  line: TaskLine;
  /** What people call a page. */
  called: (key: string) => string;
  acts: TaskActs;
  /** The page whose list this is. */
  here?: string;
  /** What else can be done with it in this list. */
  more?: ReactNode;
};

/** Done, or open again. What an agent works on or what waits for a yes is not finished by hand. */
export function Tick({ line, acts }: Pick<Own, "line" | "acts">) {
  const { me } = useSpace();
  const now = whereIs(line);
  const isDone = now === "done";
  return (
    <button type="button" className="ck" aria-pressed={isDone} disabled={!mayMove(line, me) || isHeld(line) || now === "waits" || now === "dropped"} aria-label={`Done: ${plainTitle(line.title)}`} onClick={() => void acts.move(line, ticked(line))}>
      {isDone && <Sign name="check" />}
    </button>
  );
}

/** What came out of it, at most two of them. */
export function Results({ line, called }: Pick<Own, "line" | "called">) {
  const { link } = useGoing();
  const made = line.made ?? [];
  return (
    <>
      {made.slice(0, 2).map(({ key }) => {
        const { href, onOpen } = link(pageAddress(key));
        return (
          <a key={key} className="came" href={href} onClick={onOpen} title="What came out of it">
            <Sign name="doc" />
            <bdi>{called(key)}</bdi>
          </a>
        );
      })}
      {made.length > 2 && <span className="soft">{`and ${made.length - 2} more`}</span>}
    </>
  );
}

/** Opens the page of the task. One of before has none, and gets it when somebody opens it who may change the task. For all
 * others, and once it is over, there is what happened. */
export function useTaskWay({ line, acts }: Pick<Own, "line" | "acts">) {
  const { me } = useSpace();
  const way = useGoing().link(line.own_page ? pageAddress(line.own_page) : taskAddress(line.key));
  const makes = !line.own_page && mayMove(line, me) && !["done", "dropped"].includes(whereIs(line));
  return {
    href: way.href,
    onClick: (event: React.MouseEvent) => {
      if (!makes || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return way.onOpen(event);
      event.preventDefault();
      void acts.open(line);
    },
  };
}

/** One task in a list: done or not, what it is, what came out of it, until when, who does it and how far it is. */
export function TaskItem({ line, called, acts, here, more }: Own) {
  const { me } = useSpace();
  const way = useTaskWay({ line, acts });
  const stands = STANDS[standsOf(line)];
  const who = doerOf(line);
  const asks = asksIn(line);
  const under = underOf(line, me.name, called, here);
  return (
    <li className="tl">
      <Tick line={line} acts={acts} />
      <div className="w">
        <a {...way}>
          <b>
            <Written words={line.title} />
          </b>
        </a>
        {asks !== undefined && (
          <small className="asks-you">
            <Written words={asks} />
          </small>
        )}
        {under && (
          <small>
            <bdi>{under}</bdi>
          </small>
        )}
      </div>
      <span className="tr">
        {more}
        <Results line={line} called={called} />
        {line.until && <span className="soft">{dayName(line.until)}</span>}
        {!isUnnamed(line) && (
          <span title={doerName(who, me.name)}>
            <Avatar name={who === null ? "?" : nameOf(who)} isAgent={who !== null && isAgent(who)} />
            <span className="unseen">{doerName(who, me.name)}</span>
          </span>
        )}
        <StateMenu
          line={line}
          onChoose={(to) => void acts.move(line, to)}
          trigger={
            <button type="button" className={`tag tone-${stands.tone}`}>
              {waitsWords(line, asks !== undefined) ?? stands.words}
            </button>
          }
        />
      </span>
    </li>
  );
}

/** The same task on the board. */
export function TaskCard({ line, called, acts, onHold }: Own & { onHold: () => void }) {
  const { me } = useSpace();
  const way = useTaskWay({ line, acts });
  const who = doerOf(line);
  const moves = movesOf(line, me);
  const waits = waitsFor(line);
  return (
    <li className="card tk" draggable={moves.length > 0} onDragStart={onHold}>
      <b>
        <a {...way} draggable={false}>
          <Written words={line.title} />
        </a>
      </b>
      <div className="ln">
        {!isUnnamed(line) && (
          <>
            <Avatar name={who === null ? "?" : nameOf(who)} isAgent={who !== null && isAgent(who)} />
            <bdi className="soft">{doerName(who, me.name)}</bdi>
          </>
        )}
        {waits && <span>{waits}</span>}
        <Results line={line} called={called} />
        {line.until && <span className="soft">{dayName(line.until)}</span>}
      </div>
      {moves.length > 0 && <StateMenu line={line} onChoose={(to) => void acts.move(line, to)} trigger={<SignButton sign="more" name={`Move ${plainTitle(line.title)}`} />} />}
    </li>
  );
}
