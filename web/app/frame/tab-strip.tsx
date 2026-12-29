import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";

import { SignButton } from "../../design/button.tsx";
import type { SignName } from "../../design/signs.tsx";
import { KeptState } from "../history.ts";
import { useGoing, type Going } from "../using.tsx";
import { added, closed, named, NONE, readKept, recentPages, visited, type OpenTab, type OpenTabs } from "./open-tabs.ts";

type Tabs = {
  now: OpenTabs;
  /** Keeps a page in a tab behind the one that is read. */
  add: (to: string, name: string) => void;
  close: (to: string) => void;
  /** The page that is read says what it is called. */
  name: (name: string, sign: SignName) => void;
};
const TabsContext = createContext<Tabs>({ now: NONE, add: () => undefined, close: () => undefined, name: () => undefined });
export const TabsHolder = TabsContext.Provider;

const ownState = new KeptState();

const addressOfPlace = ({ path, query }: Going["place"]): string => path + (query.size ? `?${query}` : "");

/** The tabs of the app. They stand in the history of the browser over a reload, and nowhere else: they go with its tab. */
export function useOpenTabs({ place, go }: Pick<Going, "place" | "go">): Tabs {
  const to = addressOfPlace(place);
  const [kept, set] = useState<OpenTabs>(() => readKept(history.state?.tabs));
  // Drawn with the page at once, so that no tab has the name of the page before.
  const now = useMemo(() => visited(kept, to), [kept, to]);
  if (now !== kept) set(now);
  // Soon after each change, and not only when the page is left: a browser can lose what is written then. A new entry in the
  // history begins without them, so `to` counts too.
  useEffect(() => ownState.put({ tabs: now }), [now, to]);
  useEffect(() => {
    const leave = () => ownState.write();
    addEventListener("pagehide", leave);
    return () => removeEventListener("pagehide", leave);
  }, []);
  const add = useCallback((to: string, name: string) => set((was) => added(was, to, name)), []);
  const name = useCallback((name: string, sign: SignName) => set((was) => named(was, to, name, sign)), [to]);
  const close = useCallback(
    (one: string) => {
      const { tabs, to } = closed(now, one);
      set(tabs);
      if (to !== undefined) go(to);
    },
    [now, go],
  );
  return useMemo(() => ({ now, add, close, name }), [now, add, close, name]);
}

/** The page tells its title to the tab, and Find knows it later as a page of before. */
export function useTabName(title: string, sign: SignName): void {
  const { name } = useContext(TabsContext);
  useEffect(() => name(title, sign), [name, title, sign]);
}

export const useRecentPages = (): readonly OpenTab[] => recentPages(useContext(TabsContext).now);

/** Several pages at hand, above the bar. One page alone needs no strip. */
export function TabStrip() {
  const { now, close } = useContext(TabsContext);
  const { link } = useGoing();
  if (now.all.length < 2) return null;
  return (
    <nav id="strip" aria-label="Open tabs">
      {now.all.map(({ to, name }, at) => {
        const { href, onOpen } = link(to);
        const called = name || "Opening…";
        return (
          <div key={to} className={at === now.at ? "cur" : undefined}>
            <a href={href} aria-current={at === now.at ? "page" : undefined} title={called} onClick={onOpen}>
              {called}
            </a>
            <SignButton sign="close" name={`Close ${called}`} onClick={() => close(to)} />
          </div>
        );
      })}
    </nav>
  );
}
