import { createContext, useEffect, useRef, type ReactNode, type RefObject } from "react";

import type { Favourites } from "../../client/shapes.ts";
import { Row } from "../../design/row.tsx";
import { Sign } from "../../design/signs.tsx";
import { hold } from "../heights.ts";
import { LOOKS, lookOf } from "../looks.ts";
import { FAVOURITES, placeIn } from "../questions.ts";
import { Trash } from "../trash/index.tsx";
import { useAnswer, useGoing } from "../using.tsx";
import { namesIn } from "../words.ts";
import { SideAgents } from "../harness/index.ts";
import { Account } from "./account.tsx";
import { addressOf, Handbook, Places, Skills } from "./places.tsx";

type Side = {
  isShown: boolean;
  /** It lies above the page, because there is no room beside it. */
  isAbove: boolean;
  turn: () => void;
  /** The button that shows it again. */
  button: RefObject<HTMLButtonElement | null>;
};
export const SideContext = createContext<Side>({ isShown: true, isAbove: false, turn: () => undefined, button: { current: null } });

/** The list of everything, beside every page. All of it moves together, as in the design. */
export function SideList({ onHide, onFind, adds }: { onHide: () => void; onFind: () => void; adds: ReactNode }) {
  const { place, link } = useGoing();
  const row = (to: string) => {
    const { href, onOpen } = link(to);
    return { href, onOpen, isHere: place.path === to };
  };
  const side = useRef<HTMLElement>(null);
  const tree = useRef<HTMLDivElement>(null);
  const here = placeIn(place.path, place.query) ?? place.path;
  // In a low window the page that is read can stand further down, and the lists above it come one after the other. What is
  // in sight already does not move.
  useEffect(() => {
    const show = () => side.current?.querySelector('[aria-current="page"]')?.scrollIntoView({ block: "nearest" });
    show();
    return side.current ? hold(tree.current, show, side.current) : undefined;
  }, [here]);
  return (
    <nav ref={side} id="side" aria-label="This space">
      <div className="top">
        <Account />
        <button type="button" aria-label="Hide this list" title="Hide this list" onClick={onHide}>
          <Sign name="side" />
        </button>
      </div>
      <button type="button" className="nav" onClick={onFind}>
        <Sign name="find" />
        Find or ask
      </button>
      {adds}
      <Row look={LOOKS.today} name="Today" {...row("/today")} />
      <Row look={LOOKS.graph} name="Graph" {...row("/graph")} />
      <div ref={tree} id="tree">
        <Kept />
        <h2>Spaces</h2>
        <Places place="" depth={0} />
        <Handbook />
      </div>
      <h2>Team</h2>
      <Row look={LOOKS.people} name="People and agents" {...row("/people")} />
      <SideAgents />
      <Skills />
      <Row look={LOOKS.tasks} name="Tasks" {...row("/tasks")} />
      <Row look={LOOKS.journal} name="Journal" {...row("/journal")} />
      <Trash />
    </nav>
  );
}

/** What this person keeps at the side. Nobody else sees it. */
function Kept() {
  const { link } = useGoing();
  const { value } = useAnswer<Favourites>(FAVOURITES);
  if (!value?.favourites.length) return null;
  const nameOf = namesIn(value.favourites);
  return (
    <>
      <h2>Favourites</h2>
      <ul>
        {value.favourites.map(({ key, page }) => (
          <li key={key}>
            <Row isFlat look={lookOf(key, page)} name={nameOf(key)} {...link(addressOf(key, page))} />
          </li>
        ))}
      </ul>
    </>
  );
}
