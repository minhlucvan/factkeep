import { createContext, useLayoutEffect, useRef, useState, type RefObject } from "react";

import type { Favourites } from "../../client/shapes.ts";
import { Row } from "../../design/row.tsx";
import { Sign } from "../../design/signs.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { FAVOURITES } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { namesIn } from "../words.ts";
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

/** The list of everything, beside every page. What is for every day stays in sight, and only the pages move. */
export function SideList({ onHide, onFind }: { onHide: () => void; onFind: () => void }) {
  const { place, link } = useGoing();
  const [box, cut] = useCut();
  const row = (to: string) => {
    const { href, onOpen } = link(to);
    return { href, onOpen, isHere: place.path === to };
  };
  const trash = link("/trash");
  return (
    <nav id="side" aria-label="This space">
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
      <Row look={LOOKS.today} name="Today" {...row("/today")} />
      <div ref={box} className={`moves${cut.above ? " cut-above" : ""}${cut.below ? " cut-below" : ""}`}>
        <div id="tree">
          <Kept />
          <h2>Spaces</h2>
          <Places place="" depth={0} />
          <Handbook />
        </div>
      </div>
      <div className="foot">
        <h2>Team</h2>
        <Row look={LOOKS.people} name="People and agents" {...row("/people")} />
        <Skills />
        <Row look={LOOKS.tasks} name="Tasks" {...row("/tasks")} />
        <Row look={LOOKS.journal} name="Journal" {...row("/journal")} />
        <a className="nav" href={trash.href} onClick={trash.onOpen}>
          <Sign name="trash" />
          Trash
        </a>
      </div>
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

/** Whether something above or below is out of sight. A row that is half gone without a line looks like a fault. */
function useCut(): [RefObject<HTMLDivElement | null>, { above: boolean; below: boolean }] {
  const box = useRef<HTMLDivElement>(null);
  const [cut, setCut] = useState({ above: false, below: false });
  useLayoutEffect(() => {
    const own = box.current;
    const inside = own?.firstElementChild;
    if (!own || !inside) return;
    const look = () => {
      const now = { above: own.scrollTop > 0, below: own.scrollTop + own.clientHeight < own.scrollHeight - 1 };
      setCut((last) => (last.above === now.above && last.below === now.below ? last : now));
    };
    const sizes = new ResizeObserver(look);
    sizes.observe(own);
    sizes.observe(inside);
    own.addEventListener("scroll", look, { passive: true });
    return () => {
      sizes.disconnect();
      own.removeEventListener("scroll", look);
    };
  }, []);
  return [box, cut];
}
