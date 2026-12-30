import { Fragment, useEffect, useRef, useState, type MouseEvent } from "react";

import type { Agents, Called, FollowableList, Found } from "../../client/shapes.ts";
import { Finder } from "../../design/finder.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { useAskable } from "../asking.ts";
import { Caps } from "../by-keys/caps.tsx";
import { hears, keys } from "../keys.ts";
import { AGENTS, calledOf, folderAddress, FOLLOWABLE, foundBy, placeIn } from "../questions.ts";
import { start as startWork, startsFor } from "../starting.tsx";
import { useAnswer, useGoing, useOpening, useSpace, useTelling } from "../using.tsx";
import { many, nameOf, parents, placeName, whyOf } from "../words.ts";
import type { Makes } from "./finder.ts";
import { doable, type Doable } from "./doable.ts";
import { Hits } from "./found-lines.tsx";
import { hasAll, inOrder, type Group } from "./in-order.ts";
import { useRecentPages } from "./tab-strip.tsx";

/** So many are shown while someone types. All of them have a page of their own. */
const MOST = 7;
/** So many of them can be results of work that have no place yet. More of those are found with more words. */
const DRAFTS = 2;
const FEW = 4;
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
  const { value: team } = useAnswer<Agents>(isOpen ? AGENTS : null);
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
  const { value: called } = useAnswer<Called>(isOpen && !asked ? calledOf([...new Set(recent.flatMap(({ to }) => parents(keyIn(to)).at(-1) ?? []))]) : null);
  // What is on the screen says what it can do, also while the box is open.
  const [now, setNow] = useState(() => keys.now());
  useEffect(() => hears(({ is }) => is === "can" && setNow(keys.now())), []);
  const { here, anywhere } = doable(words, now);
  const command = ({ id, name, sign, careful }: Doable) => (
    <button
      key={id}
      type="button"
      {...(careful && { "data-careful": "" })}
      onClick={() => {
        onOpen(false);
        // The box gives the keyboard back when it closes, and what comes takes it after that.
        setTimeout(() => keys.run(id, "click"));
      }}
    >
      <Sign name={sign} />
      <span>{name}</span>
      <Caps of={id} />
    </button>
  );
  const page = useAskable();
  const ask = () => {
    onOpen(false);
    // The box to find gives the keyboard back when it closes.
    if (page) setTimeout(() => page.take(words));
    else tell("Open a page that you can write on, and ask there.");
  };
  const away = (onOpenLink: (event: MouseEvent) => void) => (event: MouseEvent) => {
    onOpen(false);
    onOpenLink(event);
  };
  const shown = asked ? last?.found : undefined;
  const drafts = shown?.drafts?.slice(0, Math.max(DRAFTS, MOST - shown.found.length)) ?? [];
  const pages = shown?.found.filter(({ key }) => !key.startsWith("agents/")).slice(0, MOST - drafts.length) ?? [];
  const tasks = shown?.tasks ?? [];
  const agents = words.trim() ? (team?.agents ?? []).filter(({ agent }) => hasAll(nameOf(agent), words)).slice(0, FEW) : [];
  const [at] = useState(() => document.querySelector("#scroll [data-list] :focus") ? undefined : document.title.replace(/ · Factkeep$/, ""));
  const were = (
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
  );
  const groups: Group[] = [
    { name: at ? `Here, on ${at}` : "Here", names: here.map(({ name }) => name), does: true, inside: here.map(command) },
    // Only until the first letter.
    { name: "You were here", names: words.trim() ? [] : recent.map(({ name }) => name), inside: were },
    { name: "Anywhere", names: anywhere.map(({ name }) => name), does: true, inside: anywhere.map(command) },
    { name: "Pages", names: [...pages, ...drafts].map(({ title }) => title), inside: <Hits found={pages} drafts={drafts} onOpen={away} /> },
    { name: "Tasks", names: tasks.map(({ title }) => title), inside: tasks.map(({ key, title, page }) => <Way key={key} to={page ? folderAddress(page) : `/t/${key.split("/").slice(1).join("/")}`} sign="list" name={title} away={away} />) },
    { name: "Agents", names: agents.map(({ agent }) => nameOf(agent)), inside: agents.map(({ agent }) => <Way key={agent} to={`/agents/${agent.slice("agents/".length)}`} sign="agent" name={nameOf(agent)} away={away} />) },
  ];
  const all = link(`/pages?${new URLSearchParams({ find: asked })}`);
  return (
    <Finder name="Find a page, do something, or ask" hint="Find a page, do something, or ask" isOpen={isOpen} onOpen={onOpen} words={words} onWords={setWords}>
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
          {inOrder(groups, words).map(({ name, inside }) => (
            <Fragment key={name}>
              <h3>{name}</h3>
              {inside}
            </Fragment>
          ))}
          {asked && <p className={shown?.total || drafts.length || tasks.length || agents.length ? "unseen" : "soft"} role="status">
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
              {`Ask “${words.trim()}” on this page`}
            </button>
          )}
        </>
      )}
    </Finder>
  );
}

/** The way to something that was found, by its name. */
function Way({ to, sign, name, away }: { to: string; sign: SignName; name: string; away: (open: (event: MouseEvent) => void) => (event: MouseEvent) => void }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} onClick={away(onOpen)}>
      <Sign name={sign} />
      <span>
        <bdi>{name}</bdi>
      </span>
    </a>
  );
}
