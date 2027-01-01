import { useRef, useState, type KeyboardEvent, type RefObject } from "react";

import type { Doc, Graph, GraphLine, GraphThing, Page } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { withBeside } from "../folder/index.tsx";
import { VersionLines, Waiting } from "../frame/index.tsx";
import { isWriting } from "../keys.ts";
import { lookOf } from "../looks.ts";
import { folderAddress, graphOf, versionAddress } from "../questions.ts";
import { useAnswer, useGoing, useIsNarrow } from "../using.tsx";
import { whyOf } from "../words.ts";
import { toHeading } from "./aim.ts";
import { CommentsTab, type Comments } from "./comments.tsx";

const TABS = [
  { id: "contents", name: "Contents" },
  { id: "comments", name: "Comments" },
  { id: "links", name: "Links" },
  { id: "history", name: "History" },
] as const;
/** Without comments at the server there is no part for them. */
export const tabsWith = (hasComments: boolean) => TABS.filter(({ id }) => id !== "comments" || hasComments);
type TabId = (typeof TABS)[number]["id"];
/** A tab that a page address may name, as `?panel=history`. */
export type PanelTab = TabId;

/** The panel a page address names, and all else that the address says. Only History is named this way; the rest is opened by the person. */
export function panelIn(query: URLSearchParams): { panel?: PanelTab; rest: URLSearchParams } {
  const rest = new URLSearchParams(query);
  const at = rest.get("panel");
  rest.delete("panel");
  return { panel: at === "history" ? "history" : undefined, rest };
}

/** Whoever goes on to the next page finds the panel as they left it. */
const kept: { isOpen: boolean; tab: TabId } = { isOpen: false, tab: "contents" };

type Panel = { isOpen: boolean; tab: TabId; onTab: (tab: TabId) => void; turn: () => void; to: (tab: TabId) => void; close: () => void; button: RefObject<HTMLButtonElement | null> };

/** Whether the panel of this page is open. Where it lies over the page, it is open only for the page that it was opened on.
 * Another page that is open beside this one has its room, until somebody asks for the panel. */
export function usePanel(page: string, isTaken = false, at?: PanelTab): Panel {
  const { place, go } = useGoing();
  const isNarrow = useIsNarrow();
  const button = useRef<HTMLButtonElement>(null);
  // An address such as `?panel=history` opens the panel on that tab once, for this page. Afterwards the person decides.
  const [now, setNow] = useState(() => (at === undefined ? { ...kept, page: "" } : { isOpen: true, tab: at, page }));
  const isOpen = now.isOpen && !isTaken && (!isNarrow || now.page === page);
  const set = (next: Partial<typeof kept>) => setNow({ ...Object.assign(kept, next), page });
  const makeRoom = () => {
    const alone = isTaken ? withBeside(place, undefined) : undefined;
    if (alone) go(alone, "instead");
  };
  return {
    isOpen,
    tab: now.tab,
    onTab: (tab) => set({ tab }),
    turn: () => {
      makeRoom();
      set({ isOpen: !isOpen });
    },
    to: (tab) => {
      makeRoom();
      set({ isOpen: !isOpen || now.tab !== tab, tab });
    },
    close: () => {
      set({ isOpen: false });
      button.current?.focus();
    },
    button,
  };
}

const onEscape = ({ isOpen, close }: Panel) => (event: KeyboardEvent): void => {
  if (!isOpen || event.key !== "Escape" || isWriting(event.target as Element)) return;
  event.preventDefault();
  close();
};

export const PanelButton = ({ panel }: { panel: Panel }) => (
  <SignButton ref={panel.button} sign="panel" name="Show or hide the panel" aria-controls="pan" aria-expanded={panel.isOpen} onKeyDown={onEscape(panel)} onClick={panel.turn} />
);

type Own = { panel: Panel; page: Pick<Page, "key" | "version" | "newest" | "links">; title: string; parts: readonly Doc[]; above: Above | undefined; comments: Comments };

/** What there is to know about a page, beside it: its headings, what was said about it, what it is tied to, and who changed it. */
export function PagePanel({ panel, page, title, parts, above, comments }: Own) {
  const isNarrow = useIsNarrow();
  const all = tabsWith(comments.isKnown);
  const tab = all.some(({ id }) => id === panel.tab) ? panel.tab : "contents";
  return (
    <aside id="pan" aria-label="About this page" onKeyDown={onEscape(panel)}>
      <Tabs name="About this page" all={all} at={tab} onChoose={panel.onTab} />
      <div role="tabpanel" aria-label={TABS.find(({ id }) => id === tab)?.name}>
        {tab === "contents" && (
          <Contents
            parts={parts}
            onGo={({ words, nth }) => {
              if (isNarrow) panel.close();
              toHeading(words, nth);
            }}
          />
        )}
        {tab === "comments" && <CommentsTab comments={comments} onShown={() => isNarrow && panel.close()} />}
        {tab === "links" && <Links place={page.key} title={title} above={above} written={page.links} />}
        {tab === "history" && (
          <>
            <VersionLines place={page.key} addressOf={(one) => (one === page.newest ? folderAddress(page.key) : versionAddress(page.key, one))} now={page.version} newest="Newest" />
            <p className="soft">Nothing is lost. Bringing one back adds a new version.</p>
          </>
        )}
      </div>
    </aside>
  );
}

/** `nth` counts the headings with the same words before it. */
type Heading = { words: string; level: number; nth: number };
const wordsOf = ({ text = "", content = [] }: Doc): string => text + content.map(wordsOf).join("");

export function headingsIn(parts: readonly Doc[]): Heading[] {
  const found: Heading[] = [];
  const look = (all: readonly Doc[]) => {
    for (const one of all) {
      if (one.type !== "heading") {
        look(one.content ?? []);
        continue;
      }
      const words = wordsOf(one).trim();
      if (words) found.push({ words, level: Number(one.attrs?.["level"]) || 1, nth: found.filter((other) => other.words === words).length });
    }
  };
  look(parts);
  return found;
}

function Contents({ parts, onGo }: { parts: readonly Doc[]; onGo: (one: Heading) => void }) {
  const all = headingsIn(parts);
  if (!all.length) return <p className="soft">The headings of the page stand here.</p>;
  const highest = Math.min(...all.map(({ level }) => level));
  return all.map((one) => (
    <button key={`${one.words} ${one.nth}`} type="button" className={`l in-${one.level - highest}`} onClick={() => onGo(one)}>
      <bdi>{one.words}</bdi>
    </button>
  ));
}

type Above = { key: string; name: string };

function Links({ place, title, above, written }: { place: string; title: string; above: Above | undefined; written: Page["links"] }) {
  const { value, why } = useAnswer<Graph>(graphOf(place));
  if (!value) return why === undefined ? <Waiting why={why} /> : <p role="alert">{whyOf(why)}</p>;
  // A place with too much in it comes without its things.
  if (!value.things.some(({ key }) => key === place)) return <p className="soft">There is too much in here to say what this page is tied to.</p>;
  return <Ties graph={value} place={place} title={title} above={above} written={written} />;
}

/** What a page is tied to. What lies in it has lines of its own, and those are left out. The graph does not know a link that
 * stands in a property, so `written` has what the page itself says. */
export function around({ things, lines }: Pick<Graph, "things" | "lines">, place: string, written: Page["links"] = {}): { to: GraphThing[]; back: GraphThing[]; on: GraphThing[] } {
  const own = things.findIndex(({ key }) => key === place);
  const others = (kind: GraphLine["kind"], isOut: boolean) => {
    const ends = lines.filter((line) => line.kind === kind).map(({ from: start, to: end }) => (isOut ? [start, end] : [end, start]) as [number, number]);
    return [...new Set(ends.filter(([near, far]) => near === own && far !== own).flatMap(([, far]) => things[far] ?? []))];
  };
  const to = others("links", true);
  for (const one of Object.values(written)) {
    if (one.to === null || one.to === place || to.some(({ key }) => key === one.to)) continue;
    to.push(things.find(({ key }) => key === one.to) ?? { key: one.to, title: one.title, kind: "page", place: "" });
  }
  return { to, back: others("links", false), on: others("rests", true) };
}

const lookOfThing = ({ key, icon }: GraphThing): Look => lookOf(key, icon === undefined ? {} : { icon });

export function Ties({ graph, place, title, above, written }: { graph: Graph; place: string; title: string; above: Above | undefined; written?: Page["links"] }) {
  const { to, back, on } = around(graph, place, written);
  const tied = [...new Map([...to, ...back, ...on].map((one) => [one.key, one])).values()];
  const others = [...(above && !tied.some(({ key }) => key === above.key) ? [{ key: above.key, title: above.name, look: lookOf(above.key, null) }] : []), ...tied.map((one) => ({ key: one.key, title: one.title, look: lookOfThing(one) }))];
  return (
    <>
      {others.length > 0 && <Net title={title} of={place} others={others.slice(0, SPOTS.length)} />}
      <h3>This page links to</h3>
      <Things all={to} none="Nothing yet" />
      <h3>Pages that link here</h3>
      <Things all={back} none="Nothing yet" />
      <h3>Rests on</h3>
      <Things all={on} none="Nothing" />
    </>
  );
}

/** So many are easy to look over. */
const FEW = 12;

function Things({ all, none }: { all: readonly GraphThing[]; none: string }) {
  const { link } = useGoing();
  const [isAll, setAll] = useState(false);
  if (!all.length) return <p className="soft">{none}</p>;
  const shown = isAll ? all : all.slice(0, FEW);
  return (
    <>
      {shown.map((one) => {
        const { href, onOpen } = link(addressOfThing(one));
        return (
          <a key={one.key} className="l" href={href} onClick={onOpen}>
            <Tile look={lookOfThing(one)} />
            <bdi>{one.title}</bdi>
          </a>
        );
      })}
      {shown.length < all.length && (
        <button type="button" className="l soft" onClick={() => setAll(true)}>
          {all.length - shown.length} more
        </button>
      )}
    </>
  );
}

/** What a program stored has no page to write in, only one that shows it. */
const addressOfThing = ({ key, kind }: Pick<GraphThing, "key" | "kind">): string => (kind === "value" ? `/w/${key}` : folderAddress(key));

const MIDDLE = { x: 150, y: 96 };

/** In which direction the others stand, in degrees. None is level with the middle, where the names would lie over each other,
 * and more than these have no room. The lists below have all. */
const SPOTS = [-150, -30, 30, 150, -90, 90];
export const placesAround = (count: number): { x: number; y: number }[] =>
  SPOTS.slice(0, count).map((degrees) => {
    const angle = (degrees / 180) * Math.PI;
    return { x: Math.round(MIDDLE.x + 104 * Math.cos(angle)), y: Math.round(MIDDLE.y + (Math.abs(degrees) === 90 ? 74 : 112) * Math.sin(angle)) };
  });

const LONGEST_NAME = 17;
const short = (name: string): string => (name.length > LONGEST_NAME ? `${name.slice(0, LONGEST_NAME).trim()}…` : name);

/** The page and its nearest, as a small picture. The drawing of the whole space takes the wheel and the arrows for itself, so
 * it does not fit in a panel that moves. The lists below say the same in words. */
export function Net({ title, of, others }: { title: string; of: string; others: readonly { key: string; title: string; look: Look }[] }) {
  const { link } = useGoing();
  const spots = placesAround(others.length);
  return (
    <svg id="net" viewBox="0 0 300 210" aria-hidden="true">
      {spots.map(({ x, y }, at) => (
        <line key={others[at]!.key} x1={MIDDLE.x} y1={MIDDLE.y} x2={x} y2={y} />
      ))}
      {others.map(({ key, title: name, look }, at) => {
        const { href, onOpen } = link(folderAddress(key));
        return (
          <a key={key} href={href} tabIndex={-1} onClick={onOpen}>
            <Spot {...spots[at]!} name={name} tone={look.tone} />
          </a>
        );
      })}
      <Spot {...MIDDLE} name={title} tone={lookOf(of, null).tone} />
    </svg>
  );
}

const Spot = ({ x, y, name, tone }: { x: number; y: number; name: string; tone: Look["tone"] }) => (
  <>
    <circle style={{ fill: `var(--${tone})` }} cx={x} cy={y} r={12} />
    <text x={x} y={y + 27} textAnchor="middle">
      {short(name)}
    </text>
  </>
);
