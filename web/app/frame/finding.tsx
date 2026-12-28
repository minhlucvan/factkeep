import { createContext, useContext, useEffect, useRef, useState, type MouseEvent } from "react";

import type { FollowableList, Found } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Finder } from "../../design/finder.tsx";
import { Sign } from "../../design/signs.tsx";
import { useAskable } from "../asking.ts";
import { FOLLOWABLE, foundBy, placeIn } from "../questions.ts";
import { start as startWork, startsFor } from "../starting.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { many, whyOf } from "../words.ts";
import { FoundLines } from "./found-lines.tsx";

/** Opens the box to look for something, with words in it if there are some. */
export const FinderContext = createContext<(words?: string) => void>(() => undefined);
export const useFinder = () => useContext(FinderContext);

/** Makes a page with this title, where one lies for whoever reads `here`, and gives its address. */
export type Makes = (space: Pick<Space, "act">, here: string | null, title: string) => Promise<string>;

/** So many are shown while someone types. All of them have a page of their own. */
const MOST = 7;
/** Nobody waits for the answer to half a word. */
const PAUSE = 150;

export function Finding({ start, isOpen, onOpen, makes }: { makes: Makes; start: string; isOpen: boolean; onOpen: (isOpen: boolean) => void }) {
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
  const { place, go, link } = useGoing();
  const { value: ways } = useAnswer<FollowableList>(isOpen && space.me.role !== "read" ? FOLLOWABLE : null);
  const isMaking = useRef(false);
  /** Makes something once, and goes to it. */
  const begin = async (make: () => Promise<string>) => {
    if (isMaking.current) return;
    isMaking.current = true;
    try {
      const to = await make();
      onOpen(false);
      go(to);
    } catch (error) {
      tell(whyOf(error));
    }
    isMaking.current = false;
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
    <Finder name="Find a page, or ask" hint={space.me.role === "read" ? "Find a page, or ask" : "Find a page, make one, or ask"} isOpen={isOpen} onOpen={onOpen} words={words} onWords={setWords}>
      {why !== undefined && asked ? (
        <p role="alert">{whyOf(why)}</p>
      ) : (
        <>
          {startsFor(ways?.pages ?? [], words).map((one) => (
            <button key={one.page.key} type="button" data-careful="" onClick={() => void begin(() => startWork(space, one.page.key, words.trim()))}>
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
          {space.me.role !== "read" && words.trim() && (
            <button type="button" data-careful="" onClick={() => void begin(() => makes(space, placeIn(place.path, place.query), words.trim()))}>
              <Sign name="plus" />
              {`New page “${words.trim()}”`}
            </button>
          )}
          {page && words.trim() ? (
            <button type="button" onClick={ask}>
              <Sign name="ask" />
              <span>
                {`Ask “${words.trim()}” on this page`}
                <small>An agent answers in the page</small>
              </span>
            </button>
          ) : (
            <p className="soft">To ask something, open the page that it is about. The box for questions stands below its text.</p>
          )}
        </>
      )}
    </Finder>
  );
}
