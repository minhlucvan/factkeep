import { createContext, useContext, useEffect, useRef, useState, type MouseEvent } from "react";

import type { Followable, FollowableList, Found } from "../../client/shapes.ts";
import { Finder } from "../../design/finder.tsx";
import { Sign } from "../../design/signs.tsx";
import { useAskable } from "../asking.ts";
import { FOLLOWABLE, foundBy } from "../questions.ts";
import { start as startWork, startsFor } from "../starting.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { many, whyOf } from "../words.ts";
import { FoundLines } from "./found-lines.tsx";

/** Opens the box to look for something, with words in it if there are some. */
export const FinderContext = createContext<(words?: string) => void>(() => undefined);
export const useFinder = () => useContext(FinderContext);

/** So many are shown while someone types. All of them have a page of their own. */
const MOST = 7;
/** Nobody waits for the answer to half a word. */
const PAUSE = 150;

export function Finding({ start, isOpen, onOpen }: { start: string; isOpen: boolean; onOpen: (isOpen: boolean) => void }) {
  const [words, setWords] = useState(start);
  const [asked, setAsked] = useState(start.trim());
  useEffect(() => {
    const timer = setTimeout(() => setAsked(words.trim()), PAUSE);
    return () => clearTimeout(timer);
  }, [words]);
  const { value, why } = useAnswer<Found>(isOpen && asked ? foundBy(asked) : null);
  // The last list stays until the next one is here, or it would jump with each letter.
  const [last, setLast] = useState<{ asked: string; found: Found }>();
  if (value && last?.found !== value) setLast({ asked, found: value });
  const space = useSpace();
  const { tell } = useTelling();
  const { go, link } = useGoing();
  const { value: ways } = useAnswer<FollowableList>(isOpen && space.me.role !== "read" ? FOLLOWABLE : null);
  const isStarting = useRef(false);
  const begin = async ({ page: { key } }: Followable) => {
    if (isStarting.current) return;
    isStarting.current = true;
    try {
      const to = await startWork(space, key, words.trim());
      onOpen(false);
      go(to);
    } catch (error) {
      tell(whyOf(error));
    }
    isStarting.current = false;
  };
  const page = useAskable();
  const ask = () => {
    onOpen(false);
    // The box to find gives the keyboard back when it closes.
    if (page) setTimeout(() => page.take(words));
  };
  const all = link(`/pages?${new URLSearchParams({ find: asked })}`);
  const away = (onOpenLink: (event: MouseEvent) => void) => (event: MouseEvent) => {
    onOpen(false);
    onOpenLink(event);
  };
  const shown = asked ? last?.found : undefined;
  return (
    <Finder name="Find a page, or ask" hint="Find or ask" isOpen={isOpen} onOpen={onOpen} words={words} onWords={setWords}>
      {why !== undefined && asked ? (
        <p role="alert">{whyOf(why)}</p>
      ) : (
        <>
          {startsFor(ways?.pages ?? [], words).map((one) => (
            <button key={one.page.key} type="button" onClick={() => void begin(one)}>
              <Sign name="list" />
              <span>
                {`Start “${words.trim()}”`}
                <small>{`It follows ${one.title}`}</small>
              </span>
            </button>
          ))}
          {shown && <FoundLines isShort found={shown.found.slice(0, MOST)} onOpen={away} />}
          <p className={shown?.total ? "unseen" : "soft"} role="status">
            {!asked ? "Type a word of the page that you look for." : !shown ? "" : shown.total ? many(shown.total, "page") : "No page has these words. Try fewer, or another one."}
          </p>
          {shown && shown.total > 0 && (
            <a href={all.href} onClick={away(all.onOpen)}>
              <Sign name="find" />
              {shown.total > MOST ? `Show all ${shown.total.toLocaleString("en-GB")}` : "Show this list as a page"}
            </a>
          )}
          {page && words.trim() ? (
            <button type="button" onClick={ask}>
              <Sign name="ask" />
              Ask this under the open page
            </button>
          ) : (
            <p className="soft">To ask something, open the page that it is about. The box for questions stands below its text.</p>
          )}
        </>
      )}
    </Finder>
  );
}
