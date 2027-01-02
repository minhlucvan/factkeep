import { createContext, useContext, useEffect, useRef, type ReactNode, type RefObject } from "react";

import type { Agents, Favourites, HandIns, Page, Today } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Row } from "../../design/row.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { isMarkedAtTasks, taskOfDraft } from "../handed.ts";
import { hold } from "../heights.ts";
import { lookOfAgent, LOOKS, lookOf } from "../looks.ts";
import { AGENTS, FAVOURITES, HAND_INS, pageOf, TODAY } from "../questions.ts";
import { waitsForMe } from "../waits.ts";
import { Trash } from "../trash/index.tsx";
import { useAnswer, useGoing, useOpening, useSpace } from "../using.tsx";
import { nameOf, namesIn } from "../words.ts";
import { says } from "../key-names.ts";
import { isItsPage, ItsHandbook, shownAt } from "../harness/index.ts";
import { Account } from "./account.tsx";
import { Me } from "./me.tsx";
import { PlaceMenu } from "./place-menu.tsx";
import { addressOf, agentIn, Company, hereOf, isApart, Places, useRowMenu } from "./places.tsx";
import { canPass, WaitsAtSide } from "./waiting.tsx";
import { usePersonalSpace } from "./personal.ts";

type Side = {
  isShown: boolean;
  /** It lies above the page, because there is no room beside it. */
  isAbove: boolean;
  turn: () => void;
  /** The button that shows it again. */
  button: RefObject<HTMLButtonElement | null>;
  /** Whether the panel of keys is open. */
  hasKeys: boolean;
  showKeys: (isShown: boolean) => void;
};
export const SideContext = createContext<Side>({ isShown: true, isAbove: false, turn: () => undefined, button: { current: null }, hasKeys: false, showKeys: () => undefined });

/** The list of everything, beside every page. The name of the space stands at its head and who one is at its foot, and only
 * what is between them moves. */
export function SideList({ onFind, adds }: { onFind: () => void; adds: ReactNode }) {
  const { place } = useGoing();
  const { role } = useSpace().me;
  const { newPage } = useOpening();
  const { hasKeys, showKeys } = useContext(SideContext);
  const isPersonal = usePersonalSpace();
  const list = useRef<HTMLDivElement>(null);
  const all = useRef<HTMLDivElement>(null);
  const here = hereOf(place) ?? place.path;
  // A thing stored at `/w/` is never a page of text, so asking for it as one only makes a missing page.
  const isAtTasks = useIsAtTasks(place.path.startsWith("/w/") ? null : hereOf(place));
  // Whoever moved the list finds it where it was. Only a page that is out of sight comes into it.
  useEffect(() => {
    const show = () => list.current?.querySelector('[aria-current="page"]')?.scrollIntoView({ block: "nearest" });
    show();
    return list.current ? hold(all.current, show, list.current) : undefined;
  }, [here]);
  return (
    <nav id="side" aria-label="This space">
      <div className="hd">
        <Account />
      </div>
      <div className="mid" ref={list}>
        <div ref={all}>
          <button type="button" className="nav" {...says("find")} onClick={onFind}>
            <Sign name="find" />
            Search
            <kbd aria-hidden="true">⌘K</kbd>
          </button>
          {adds}
          <Line to="/home" name="Home" sign="home" does="home" />
          <Line to="/today" name="Today" sign="sun" does="today">
            <Count />
          </Line>
          <Line to="/graph" name="Graph" sign="graph" does="graph" />
          <PlaceMenu>
            <Kept />
            <div className="side-head">
              <h2>Pages</h2>
              {role !== "read" && <SignButton sign="plus" name="New page in Pages" onClick={({ altKey }) => newPage("", { isAtOnce: altKey })} />}
            </div>
            <Places place="" depth={0} isElsewhere={isAtTasks} />
            <Company />
          </PlaceMenu>
          {isPersonal !== true && (
            <>
              <h2>Team</h2>
              <Team to="/people" does="members" name="Members" look={LOOKS.people} />
              <OfAgent />
              <Team to="/tasks" does="tasks" name="Tasks" look={LOOKS.tasks} isHere={isAtTasks} />
              <Team to="/journal" does="journal" name="Journal" look={LOOKS.journal} />
            </>
          )}
        </div>
      </div>
      <div className="ft">
        <Trash />
        <Me onKeys={() => showKeys(!hasKeys)} />
      </div>
    </nav>
  );
}

/** The agent that somebody is at stands below the members, with its own pages, however it runs. */
function OfAgent() {
  const { place, link } = useGoing();
  const within = agentIn(place.path, hereOf(place));
  const { value } = useAnswer<Agents>(within === undefined ? null : AGENTS);
  const line = value?.agents.find(({ agent }) => agent === within);
  if (within === undefined || !line) return null;
  return (
    <ul>
      <li>
        <Row look={lookOfAgent(line)} name={nameOf(within)} depth={1} {...link(`/${within}`)} isHere={place.path === `/${within}` && !isItsPage(shownAt(place.query))} more={<NewIn agent={within} />} />
        <ul key={within}>
          <ItsHandbook line={line} depth={2} />
          <Places place={within} depth={2} isWithin />
        </ul>
      </li>
    </ul>
  );
}

function NewIn({ agent }: { agent: string }) {
  const { role } = useSpace().me;
  const { newPage } = useOpening();
  if (role === "read") return null;
  return <SignButton isInRow sign="plus" name={`New page in ${nameOf(agent)}`} onClick={({ altKey }) => newPage(agent, { isAtOnce: altKey })} />;
}

/** Whether the page that is open is work or its plan, which the list below does not have, or what came out of one and has no place
 * yet. The page itself asks the same, so this costs nothing. */
function useIsAtTasks(here: string | null): boolean {
  const isPlace = here !== null && !isApart(here);
  const { value } = useAnswer<Page>(isPlace ? pageOf(here) : null);
  return (here !== null && taskOfDraft(here) !== undefined) || (value !== undefined && isMarkedAtTasks(value));
}

/** A place that is no page. It has a sign and no tile. */
function Line({ to, name, sign, does, children }: { to: string; name: string; sign: SignName; does: string; children?: ReactNode }) {
  const { place, link } = useGoing();
  const isHere = place.path === to;
  return (
    <a className={isHere ? "nav on" : "nav"} aria-current={isHere ? "page" : undefined} {...says(does)} {...onOpenOf(link(to))}>
      <Sign name={sign} />
      <span>{name}</span>
      {children}
    </a>
  );
}
const onOpenOf = ({ href, onOpen }: ReturnType<ReturnType<typeof useGoing>["link"]>) => ({ href, onClick: onOpen });

function Team({ to, does, name, look, isHere = false }: { to: string; does: string; name: string; look: (typeof LOOKS)[keyof typeof LOOKS]; isHere?: boolean }) {
  const { place, link } = useGoing();
  return <Row look={look} name={name} {...link(to)} tells={says(does)} isHere={isHere || place.path === to} />;
}

/** How much waits for this person. It is the number that Today says too. */
function Count() {
  const { role } = useSpace().me;
  const { value } = useAnswer<Today>(TODAY);
  const decides = role === "approve" || role === "manage";
  const { value: handed } = useAnswer<HandIns>(decides ? HAND_INS : null);
  const count = value ? waitsForMe(value, decides, handed?.hand_ins) : 0;
  if (!count) return null;
  return (
    <span className="n">
      {count.toLocaleString("en-GB")}
      <span className="unseen"> {count === 1 ? "waits" : "wait"} for you</span>
    </span>
  );
}

/** What this person keeps at the side. Nobody else sees it. */
export function Kept() {
  const { value, why } = useAnswer<Favourites>(FAVOURITES);
  // Most people wait only a moment, and some keep nothing here or may not. So it says something only while the server cannot
  // answer yet.
  if (!value && why !== undefined && canPass(why)) {
    return (
      <>
        <h2>Favourites</h2>
        <ul>
          <WaitsAtSide why={why} what="your favourites" />
        </ul>
      </>
    );
  }
  if (!value?.favourites.length) return null;
  const nameOf = namesIn(value.favourites);
  return (
    <>
      <h2>Favourites</h2>
      <ul>
        {value.favourites.map(({ key, page }) => (
          <Favourite key={key} at={key} page={page} name={nameOf(key)} />
        ))}
      </ul>
    </>
  );
}

function Favourite({ at, page, name }: { at: string; page: Favourites["favourites"][number]["page"]; name: string }) {
  const { link, place } = useGoing();
  const menu = useRowMenu({ key: at, name, isFolder: !page });
  return (
    <li>
      <Row look={lookOf(at, page)} name={name} {...link(addressOf(at, page))} isHere={hereOf(place) === at} {...menu} />
    </li>
  );
}
