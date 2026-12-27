import { createContext, useContext, useEffect, useState, type MouseEvent } from "react";

import type { Found } from "../../client/shapes.ts";
import { Finder } from "../../design/finder.tsx";
import { Sign } from "../../design/signs.tsx";
import { askHere, takesQuestions } from "../ask-here.ts";
import { foundBy, placeIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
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
  const { link, place } = useGoing();
  const space = useSpace();
  const page = place.path.startsWith("/pages") ? placeIn(place.path, place.query) : null;
  const ask = () => {
    onOpen(false);
    // The box to find gives the keyboard back when it closes.
    if (page) setTimeout(() => askHere(space, page, words.trim()));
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
          {page && words.trim() && takesQuestions() ? (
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
