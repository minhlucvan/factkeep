import { createContext, useContext, useEffect, useMemo, useRef, useState, type MouseEvent, type ReactNode } from "react";

import type { BriefShown } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import { Sign } from "../design/signs.tsx";
import { isApart } from "./frame/index.tsx";
import { beginPage, coming, makePage, type KindOfPage } from "./page/index.tsx";
import { folderAddress, placeIn } from "./questions.ts";
import { useGoing, useSpace, useTelling } from "./using.tsx";
import { says } from "./key-names.ts";
import { whyOf } from "./words.ts";

/** The place at the top in which a new page lies: the one that is read. Everything that has a place of its own at the side
 * takes no page this way, and then the new one lies beside the first places. */
export function placeFor(here: string | null): string {
  const top = here?.split("/")[0] ?? "";
  return isApart(top) || top === "sys" ? "" : top;
}

/** Makes a page with these words as its title, where a new one lies for whoever reads `here`, and gives its address. */
export async function makeNamed(space: Pick<Space, "act">, here: string | null, title: string): Promise<string> {
  return folderAddress((await makePage(space, title, placeFor(here))).key);
}

/** Begins a page in this place: `""` is beside the first places, and without one it goes where the reader is. `isAtOnce`,
 * for the alt key, opens an empty one without a question. `brief` opens the window with what an agent suggests for it. */
export type NewPage = (below?: string, how?: { isAtOnce?: boolean; brief?: BriefShown }) => void;

const NewPageContext = createContext<NewPage | undefined>(undefined);
/** What each plus and each "New page" calls. Nothing for whoever may only read: they see no such button. */
export const useNewPage = (): NewPage | undefined => useContext(NewPageContext);

export const opened =
  (here: string | null, { show, make }: { show: (below: string, brief: BriefShown | undefined) => void; make: (below: string) => void }): NewPage =>
  (below = placeFor(here), { isAtOnce = false, brief } = {}) =>
    isAtOnce ? make(below) : show(below, brief);

const useWindow = coming(() => import("./new-page-window.tsx"));

/** Holds the one window, so that each button of the app opens the same. */
export function NewPageWindow({ children }: { children: ReactNode }) {
  const space = useSpace();
  const { place, go } = useGoing();
  const { tell } = useTelling();
  const [below, setBelow] = useState<string>();
  const [first, setFirst] = useState<BriefShown>();
  const isMaking = useRef(false);
  const { part, why } = useWindow(below !== undefined);
  useEffect(() => {
    if (why === undefined) return;
    setBelow(undefined);
    tell("The window for a new page did not come. Load the page again, or hold the alt key while you press the plus.");
  }, [why, tell]);
  /** Two quick presses make one page. */
  const make = async (kind: KindOfPage, below: string) => {
    if (isMaking.current) return;
    isMaking.current = true;
    try {
      const { key, why } = await beginPage(space, kind, below);
      setBelow(undefined);
      go(folderAddress(key));
      if (why !== undefined) tell(whyOf(why));
    } finally {
      isMaking.current = false;
    }
  };
  const here = placeIn(place.path, place.query);
  const isWriting = space.me.role !== "read";
  const show = (below: string, brief: BriefShown | undefined) => {
    setFirst(brief);
    setBelow(below);
  };
  const open = useMemo(() => (isWriting ? opened(here, { show, make: (below) => void make("page", below).catch((error: unknown) => tell(whyOf(error))) }) : undefined), [here, isWriting, space, go]);
  return (
    <NewPageContext value={open}>
      {children}
      {below !== undefined && part && <part.Window key={first?.brief ?? ""} below={below} first={first} onPlace={setBelow} onBegin={(kind) => make(kind, below)} onClose={() => setBelow(undefined)} />}
    </NewPageContext>
  );
}

/** "New page" at the side. */
export function NewPageButton() {
  const open = useNewPage();
  if (!open) return null;
  return (
    <button type="button" className="nav" {...says("page")} aria-haspopup="dialog" onClick={(event: MouseEvent) => open(undefined, { isAtOnce: event.altKey })}>
      <Sign name="plus" />
      New page
    </button>
  );
}
