import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import { choose, chosen } from "../../client/kept.ts";
import { Button } from "../../design/button.tsx";
import { hears, useCommands } from "../keys.ts";
import { coming } from "../on-need.ts";
import { useGoing, useIsNarrow, useTelling } from "../using.tsx";
import { FinderContext, type Makes } from "./finder.ts";
import { SideContext, SideList } from "./side.tsx";
import { TabStrip } from "./tab-strip.tsx";

/** Nobody needs it to read a page, so it is no part of the first load. */
const loadFinding = () => import("./finding.tsx");
const useFinding = coming(loadFinding);
/** The page is there to read before anybody moves through it with keys. */
const useByKeys = coming(() => import("../by-keys/index.tsx"));

/** The list at the side, the box to look for something, and what a person has to know. The page itself brings its bar.
 * `adds` is the way to a new page, and `makes` makes one with a title. Both use this folder, so they come from outside. */
export function Frame({ news, onNews, at, adds, makes, children }: { adds: ReactNode; makes: Makes; news: string; onNews: (() => void) | undefined; at: string; children: ReactNode }) {
  const isNarrow = useIsNarrow();
  const [isHidden, setHidden] = useState(false);
  // The trash stands in this list. On a phone an address that opens it has to open the list too.
  const asksForTrash = useGoing().place.query.get("show") === "trash";
  const [isAbove, setAbove] = useState(asksForTrash);
  const button = useRef<HTMLButtonElement>(null);
  const side = useRef<HTMLDivElement>(null);
  const isShown = isNarrow ? isAbove : !isHidden;
  const turn = useCallback(() => (isNarrow ? setAbove : setHidden)((now) => !now), [isNarrow]);
  // It stands here and not at the side, which can be hidden.
  const [hasKeys, setHasKeys] = useState(() => chosen("keys") === "shown");
  const showKeys = useCallback((isShown: boolean) => {
    choose("keys", isShown ? "shown" : undefined);
    setHasKeys(isShown);
  }, []);
  const { part: byKeys } = useByKeys(true);
  const context = useMemo(() => ({ isShown, isAbove: isNarrow && isAbove, turn, button, hasKeys, showKeys }), [isShown, isNarrow, isAbove, turn, hasKeys, showKeys]);

  // Whoever went somewhere wants to see it.
  const [last, setLast] = useState({ at, asksForTrash });
  if (last.at !== at) {
    setLast({ at, asksForTrash });
    // The trash takes its question off the address as soon as it is open. That is no way to another page.
    setAbove(asksForTrash || (last.asksForTrash && isAbove));
  }
  useEffect(() => {
    if (context.isAbove) side.current?.querySelector<HTMLElement>("button")?.focus();
  }, [context.isAbove]);
  const hide = () => {
    turn();
    // The page is no longer behind it only after React has drawn it.
    setTimeout(() => button.current?.focus());
  };

  const [finding, setFinding] = useState({ isOpen: false, start: "", turn: 0 });
  const find = useCallback((start = "") => setFinding(({ turn: before }) => ({ isOpen: true, start, turn: before + 1 })), []);
  const { part: box, why: whyNoBox } = useFinding(finding.isOpen);
  const { say, tell } = useTelling();
  // A browser does not ask again for a part that failed once, so each press says what helps.
  useEffect(() => {
    if (whyNoBox === undefined || !finding.isOpen) return;
    setFinding((now) => ({ ...now, isOpen: false }));
    tell("The box to find did not come. Load the page again.");
  }, [whyNoBox, finding.isOpen, tell]);
  // It comes while nobody waits for it, so that it is there at the first press.
  useEffect(() => void loadFinding().catch(() => undefined), []);
  useEffect(() => hears(({ is }) => is === "typing" && say({ says: "No text is open, so nothing was decided." })), [say]);
  // The keys that people know from other programs. A second time they close it.
  useCommands({
    find: () => setFinding(({ isOpen, start, turn: before }) => (isOpen ? { isOpen: false, start, turn: before } : { isOpen: true, start: "", turn: before + 1 })),
    side: turn,
  });

  return (
    <SideContext value={context}>
      <FinderContext value={find}>
        {isShown && (
          <div
            ref={side}
            className="side"
            onKeyDown={(event) => {
              if (event.key !== "Escape" || !context.isAbove) return;
              event.preventDefault();
              hide();
            }}
          >
            {context.isAbove && <div className="beside" onClick={hide} />}
            <SideList onFind={() => find()} adds={adds} />
          </div>
        )}
        <main id="main">
          <div id="news" role="status">
            {news && (
              <>
                <p>{news}</p>
                {onNews && (
                  <Button kind="quiet" onClick={onNews}>
                    Close
                  </Button>
                )}
              </>
            )}
          </div>
          <TabStrip />
          {children}
        </main>
        {byKeys && <byKeys.default isShown={hasKeys} onShow={showKeys} />}
        {box && <box.Finding key={finding.turn} makes={makes} start={finding.start} isOpen={finding.isOpen} onOpen={(isOpen) => setFinding((now) => ({ ...now, isOpen }))} />}
      </FinderContext>
    </SideContext>
  );
}
