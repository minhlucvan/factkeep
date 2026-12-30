import { useEffect, useRef, useState, type ReactNode } from "react";
import { flushSync } from "react-dom";

import type { Doc } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { Naming } from "../folder/index.tsx";
import { folderAddress, placeIn } from "../questions.ts";
import { useTelling, type Place } from "../using.tsx";
import { REVEAL } from "./aim.ts";
import type { TabsNow } from "./editor/index.tsx";

const NAME = "tab";
/** The first tab has the properties, the comments and the text before the first heading that is a tab. */
const FIRST = "About";
/** A heading without a word is a tab too. */
const calledIn = (name: string): string => name || "New tab";

const wordsOf = ({ text = "", content = [] }: Doc): string => text + content.map(wordsOf).join("");
const isTab = ({ type, attrs }: Doc): boolean => type === "heading" && attrs?.["tab"] === true;

export const tabsOf = (parts: readonly Doc[]): string[] => parts.filter(isTab).map((one) => wordsOf(one).trim());

/** The text of one tab, without the heading that names it. */
export function textOf(parts: readonly Doc[], tab: number): readonly Doc[] {
  const starts = parts.flatMap((one, at) => (isTab(one) ? [at] : []));
  const now = Math.min(tab, starts.length);
  return parts.slice(now ? starts[now - 1]! + 1 : 0, starts[now] ?? parts.length);
}

/** In which tab a heading stands. `nth` tells it from those before it with the same words. */
export function tabOf(parts: readonly Doc[], words: string, nth: number): number | undefined {
  let [tab, left] = [0, nth];
  for (const one of parts) {
    if (isTab(one)) tab++;
    if (one.type === "heading" && wordsOf(one).trim() === words && left-- === 0) return tab;
  }
  return undefined;
}

/** The tab that an address names, and all else that it says. */
export function tabIn(query: URLSearchParams): { tab: number; rest: URLSearchParams } {
  const rest = new URLSearchParams(query);
  const tab = Number(rest.get(NAME));
  rest.delete(NAME);
  return { tab: Number.isSafeInteger(tab) && tab > 0 ? tab : 0, rest };
}

export function withTab({ path, query }: Pick<Place, "path" | "query">, tab: number): string {
  // New work has the address of the tasks until the server knows it.
  if (path === "/tasks") return `${path}?${new URLSearchParams([...tabIn(query).rest, ...(tab ? [[NAME, String(tab)]] : [])])}`;
  const rest = [...tabIn(query).rest].filter(([name]) => name !== "in");
  return folderAddress(placeIn(path, query) ?? "", tab ? [...rest, [NAME, String(tab)]] : rest);
}

/** The row of the tabs. Without `acts` one only reads, and a page without tabs has no row. */
export function TabsRow({ names, now, acts, isNaming, onNaming, onGo }: { names: readonly string[]; now: number; acts: TabsNow | undefined; isNaming: boolean; onNaming: (isOn: boolean) => void; onGo: (tab: number) => void }) {
  const { say, tell } = useTelling();
  const plus = useRef<HTMLButtonElement>(null);
  const more = useRef<HTMLButtonElement>(null);
  const [isRenaming, setRenaming] = useState(false);
  const at = Math.min(now, names.length);
  const name = calledIn(names[at - 1] ?? "");
  const choose = (id: string) => {
    if (id === "name") return setRenaming(true);
    if (id !== "away") return void (acts?.move(at, id === "left" ? -1 : 1) || tell("It stands there already."));
    acts?.takeAway(at);
    say({ says: `“${name}” is no tab any more. Its text stands below a heading.`, ...(acts && { undo: acts.undo }) });
  };
  return (
    <>
      {names.length > 0 && (
        <Tabs name="Tabs of this page" all={[FIRST, ...names.map(calledIn)].map((name, at) => ({ id: String(at), name }))} at={String(at)} onChoose={(id) => onGo(Number(id))}>
          {acts && at > 0 && (
            <Menu
              trigger={<SignButton ref={more} sign="more" name={`More for the tab ${name}`} />}
              groups={[
                {
                  items: [
                    { id: "name", name: "Rename", sign: "pen", isLeading: true },
                    { id: "left", name: "Move left", sign: "move", isOff: at === 1 },
                    { id: "right", name: "Move right", sign: "move", isOff: at === names.length },
                  ],
                },
                { items: [{ id: "away", name: "Take the tab away", says: "Its text stays on the page", sign: "close" }] },
              ]}
              onChoose={choose}
            />
          )}
          {acts && <SignButton ref={plus} sign="plus" name="A new tab" onClick={() => onNaming(true)} />}
        </Tabs>
      )}
      {acts && (
        <>
          <Naming
            key={`new ${isNaming}`}
            title="A new tab"
            label="Name of the tab"
            start=""
            act="Add it"
            back={plus}
            isOpen={isNaming}
            onOpen={onNaming}
            onName={(name) => {
              acts.add(name);
              return Promise.resolve(true);
            }}
          />
          <Naming
            key={`name ${isRenaming}`}
            title="Rename this tab"
            label="Name of the tab"
            start={names[at - 1] ?? ""}
            act="Rename"
            back={more}
            isOpen={isRenaming}
            onOpen={setRenaming}
            onName={(name) => {
              acts.rename(at, name);
              return Promise.resolve(true);
            }}
          />
        </>
      )}
    </>
  );
}

/** The text of a page to read, in its tabs. All of it is there, so whoever looks for a heading or marked words finds them, and
 * their tab opens. */
export function TextInTabs({ parts, tab, onTab, children }: { parts: readonly Doc[]; tab: number; onTab: (tab: number) => void; children: (parts: readonly Doc[]) => ReactNode }) {
  const box = useRef<HTMLDivElement>(null);
  const names = tabsOf(parts);
  const now = Math.min(tab, names.length);
  useEffect(() => {
    const it = box.current;
    const turn = ({ target }: Event) => {
      const at = [...(it?.children ?? [])].findIndex((one) => one.contains(target as Node));
      if (names.length && at >= 0 && at !== now) flushSync(() => onTab(at));
    };
    it?.addEventListener(REVEAL, turn);
    return () => it?.removeEventListener(REVEAL, turn);
  });
  return (
    <div id="doc" ref={box}>
      {!names.length
        ? children(parts)
        : ["", ...names].map((name, at) => (
            <div key={at} hidden={at !== now}>
              {/* It stands in the row above. Whoever looks for it by its words still finds it. */}
              {at > 0 && <h2 hidden>{name}</h2>}
              {children(textOf(parts, at))}
            </div>
          ))}
    </div>
  );
}
