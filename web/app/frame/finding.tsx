import { createContext, useContext, useEffect, useRef, useState, type MouseEvent } from "react";

import type { Called, FollowableList, Found } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Finder } from "../../design/finder.tsx";
import { Sign } from "../../design/signs.tsx";
import { useAskable } from "../asking.ts";
import { calledOf, FOLLOWABLE, foundBy, placeIn } from "../questions.ts";
import { start as startWork, startsFor } from "../starting.tsx";
import { useAnswer, useGoing, useOpening, useSpace, useTelling } from "../using.tsx";
import { many, parents, placeName, whyOf } from "../words.ts";
import { doable, isMeant } from "./doable.ts";
import { Hits } from "./found-lines.tsx";
import { useRecentPages } from "./tab-strip.tsx";

/** Opens the box to look for something, with words in it if there are some. */
export const FinderContext = createContext<(words?: string) => void>(() => undefined);
export const useFinder = () => useContext(FinderContext);

/** Makes a page with this title, where one lies for whoever reads `here`, and gives its address. */
export type Makes = (space: Pick<Space, "act">, here: string | null, title: string) => Promise<string>;

/** So many are shown while someone types. All of them have a page of their own. */
const MOST = 7;
/** So many of them can be results of work that have no place yet. More of those are found with more words. */
const DRAFTS = 2;
const keyIn = (to: string): string => placeIn(to.split("?")[0]!, new URLSearchParams()) ?? "";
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
  const recent = useRecentPages();
  const opening = useOpening();
  const { value: called } = useAnswer<Called>(isOpen && !asked ? calledOf([...new Set(recent.flatMap(({ to }) => parents(keyIn(to)).at(-1) ?? []))]) : null);
  const does: Record<string, () => void> = {
    page: () => opening.newPage(),
    task: () => go("/tasks?new"),
    invite: opening.invite,
    settings: () => opening.settings(),
    plugins: () => opening.settings("plugins"),
    graph: () => go("/graph"),
    today: () => go("/today"),
    mandate: () => go("/trust?new"),
  };
  const [meant, others] = [true, false].map((first) => doable(words, space.me.role).filter(({ name }) => isMeant(words, name) === first)).map((all) => all.map(({ id, name, sign }) => (
    <button
      key={id}
      type="button"
      onClick={() => {
        onOpen(false);
        // The box gives the keyboard back when it closes, and what comes takes it after that.
        setTimeout(() => does[id]?.());
      }}
    >
      <Sign name={sign} />
      {name}
    </button>
  )));
  const page = useAskable();
  const ask = () => {
    onOpen(false);
    // The box to find gives the keyboard back when it closes.
    if (page) setTimeout(() => page.take(words));
    else tell("Open a page that you can write on, and ask there.");
  };
  const all = link(`/pages?${new URLSearchParams({ find: asked })}`);
  const away = (onOpenLink: (event: MouseEvent) => void) => (event: MouseEvent) => {
    onOpen(false);
    onOpenLink(event);
  };
  const shown = asked ? last?.found : undefined;
  const drafts = shown?.drafts?.slice(0, Math.max(DRAFTS, MOST - shown.found.length)) ?? [];
  return (
    <Finder name="Find a page, do something, or ask" hint="Find a page, do something, or ask" isOpen={isOpen} onOpen={onOpen} words={words} onWords={setWords}>
      {why !== undefined && asked ? (
        <p role="alert">{whyOf(why)}</p>
      ) : (
        <>
          {!asked && recent.length > 0 && (
            <>
              <h3>You were here</h3>
              <ul aria-label="You were here">
                {recent.map(({ to, name, sign = "doc" }) => {
                  const above = parents(keyIn(to)).at(-1);
                  const { href, onOpen: open } = link(to);
                  return (
                    <li key={to}>
                      <a href={href} onClick={away(open)}>
                        <Sign name={sign} />
                        <span>
                          <bdi>{name}</bdi>
                          {above && <small>{called?.names[above] ?? placeName(above)}</small>}
                        </span>
                      </a>
                    </li>
                  );
                })}
              </ul>
            </>
          )}
          {meant}
          {startsFor(ways?.pages ?? [], words).map((one) => (
            <button key={one.page.key} type="button" data-careful="" onClick={() => void begin(() => startWork(space, one.page.key, words.trim()))}>
              <Sign name="list" />
              <span>
                {`Start “${words.trim()}”`}
                <small>{`It follows ${one.title}`}</small>
              </span>
            </button>
          ))}
          {shown && <Hits found={shown.found.slice(0, MOST - drafts.length)} drafts={drafts} onOpen={away} />}
          {others!.length > 0 && <h3>Do</h3>}
          {others}
          {asked && <p className={shown?.total || drafts.length ? "unseen" : "soft"} role="status">
            {!shown ? "" : shown.total || drafts.length ? [shown.total ? many(shown.total, "page") : "", drafts.length ? many(drafts.length, "draft") : ""].filter(Boolean).join(", ") : "No page has these words. Try fewer, or another one."}
          </p>}
          {shown && shown.total > 0 && (
            <a className="all" href={all.href} onClick={away(all.onOpen)}>
              <Sign name="find" />
              {shown.total > MOST - drafts.length ? `Show all ${shown.total.toLocaleString("en-GB")}` : "Show this list as a page"}
            </a>
          )}
          {words.trim() && <h3>Or</h3>}
          {space.me.role !== "read" && words.trim() && (
            <button type="button" data-careful="" onClick={() => void begin(() => makes(space, placeIn(place.path, place.query), words.trim()))}>
              <Sign name="plus" />
              {`New page “${words.trim()}”`}
            </button>
          )}
          {words.trim() && (
            <button type="button" onClick={ask}>
              <Sign name="ask" />
              <span>
                {`Ask “${words.trim()}” on this page`}
                <small>An agent answers in the page</small>
              </span>
            </button>
          )}
        </>
      )}
    </Finder>
  );
}
