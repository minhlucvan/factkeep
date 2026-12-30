import { useEffect, useRef, useState, type MouseEvent } from "react";

import type { KindAtSide, Places as Answer } from "../../client/shapes.ts";
import type { ViewList } from "../../client/views.ts";
import { SignButton } from "../../design/button.tsx";
import { Deep, DropLine, Row } from "../../design/row.tsx";
import { lookOf } from "../looks.ts";
import { folderAddress, KINDS, placeIn, placesIn, VIEWS } from "../questions.ts";
import { usePlace } from "../place.ts";
import { useAnswer, useGoing, useOpening, useSpace, type Place } from "../using.tsx";
import { isMandate, isUnknown, mandateAddress, mandateAt, namesIn } from "../words.ts";
import { useOrdering, type Moves, type Over } from "./ordering.ts";
import type { OnePlace } from "./place-items.ts";
import { usePlaceMenu } from "./place-menu.tsx";
import { WaitsAtSide } from "./waiting.tsx";

type Listed = Answer["places"][number];

/** What is no text, such as a table or an image, has a page of its own. So has a mandate, which is a folder. */
export function addressOf(key: string, page: { opens: boolean; /** Where in its file something was found. */ place?: { path?: string; at: string } } | null): string {
  if (!page || page.opens) return `/pages/${key}`;
  if (isMandate(key)) return mandateAddress(key);
  return page.place ? `/w/${key}?${new URLSearchParams(page.place)}` : `/w/${key}`;
}

/** The pages that hold for everybody. */
const COMPANY = "handbook";
/** What everybody and every agent can do. */
const SKILLS = "skills";
/** What people want from agents. Its page is a list of its own, which leads to all that lies here. */
const POLICIES = "policies";
/** Folders with what agents may do without asking. They have a page of their own too. */
const MANDATED = "mandates";
/** What each kind of pages is. All of them have one page, and each has its own. */
const KIND = "types";
/** What people and agents made to see the pages in another way. Its page lists all of them. */
const VIEWED = "views";
/** What is no page of the space: "Company" has a place of its own at the side, and agents stand under "Members". */
export const isApart = (key: string): boolean => [COMPANY, POLICIES, MANDATED, KIND, VIEWED, SKILLS, "agents"].includes(key);
const OWN: Readonly<Record<string, string>> = { [POLICIES]: "/trust", [MANDATED]: "/trust?mandates", [KIND]: "/kinds" };
/** Where the way at the top leads for a place above. */
export const wayTo = (key: string): string => OWN[key] ?? (key === "agents" ? "/people" : agentIn(`/${key}`, null) === key ? `/${key}` : folderAddress(key));
/** The agent whose page is open, or one of whose own pages is. */
export const agentIn = (path: string, here: string | null): string | undefined => /^agents\/[^/]+(?=\/)/.exec(here ?? "")?.[0] ?? /^\/(agents\/[^/]+)$/.exec(path)?.[1];
/** Which place of the space is open now, also one that has a page of its own. */
export function hereOf({ path, query }: Pick<Place, "path" | "query">): string | null {
  if (path === "/trust") return query.has("mandates") || query.has("new") ? MANDATED : POLICIES;
  if (path === OWN[KIND]) return KIND;
  if (path === "/tasks" && query.has("new")) return query.get("in");
  // A file has a page of its own. The other things that are stored stand at no place of the list.
  const stored = path.startsWith("/w/") ? path.slice("/w/".length) : "";
  if (stored) return /^(sys|agents)\//.test(stored) ? null : stored;
  return path.startsWith("/trust/") ? mandateAt(path.slice("/trust/".length)) : placeIn(path, query);
}

/** So many are shown of an open place at first, so that one does not push all others away, and so many more at a press. The
 * first place is the list itself, and the server gives that many at once. */
const [FIRST, FURTHER, PART] = [8, 40, 200];
/** So few first places begin open. More of them would push the others out of sight, and ask the server for each. */
const FEW = 8;

/** What stands in one place. `""` is the first of all. With `isWithin` they go on with a
 * list that is there already. With `isElsewhere`, the page that is read belongs to another list, so
 * none of these is marked. */
export function Places({ place, depth, isElsewhere = false, isWithin = false }: { place: string; depth: number; isElsewhere?: boolean; isWithin?: boolean }) {
  const [most, setMost] = useState(place ? FIRST : PART);
  // After a press for more, the keyboard goes on with the first one that is new.
  const [next, setNext] = useState(-1);
  const more = (from: number) => {
    setNext(from);
    setMost(from + (place ? FURTHER : PART));
  };
  const all = <Part place={place} after="" before={0} most={most} depth={depth} next={next} onMore={more} isElsewhere={isElsewhere} />;
  return isWithin ? all : <ul>{all}</ul>;
}

type PartOwn = { place: string; after: string; before: number; most: number; depth: number; next: number; onMore: (from: number) => void; wasShown?: boolean; isElsewhere: boolean };

/** Which of the pages in this place leads to the page that is read, or is it. */
const towards = (place: string, here: string | null): string | null => {
  const start = place && `${place}/`;
  if (!here?.startsWith(start) || here === place) return null;
  const key = start + here.slice(start.length).split("/")[0];
  return key === start || (place === "" && isApart(key)) ? null : key;
};

/** One answer of the server, and after it the next one, as long as more are wanted. */
function Part({ place, after, before, most, depth, next, onMore, wasShown = false, isElsewhere }: PartOwn) {
  const { value, why } = useAnswer<Answer>(placesIn(place, after));
  // A few more take less room than the words that say so.
  const isAll = value !== undefined && before + value.places.length >= value.total && value.places.length <= most - before + 2;
  const nameOf = namesIn(value?.places ?? []);
  const isHere = ({ key }: Listed, at: number) => (isAll || at < most - before) && !(place === "" && isApart(key));
  const { shown, over, movesOf } = useOrdering({ place, after, all: value?.places, isHere, nameOf, isTop: before === 0 });
  const { place: address } = useGoing();
  const wanted = isElsewhere ? null : towards(place, hereOf(address));
  const isWantedShown = wasShown || wanted === null || shown.some(([{ key }]) => key === wanted);
  if (!value) return before === 0 ? <WaitsAtSide why={why} what={place ? "this place" : "your pages"} /> : null;
  const { places, total } = value;
  const end = before + (isAll ? places.length : Math.min(places.length, most - before));
  const last = places.at(-1);
  return (
    <>
      {shown.map(([one, at]) => (
        <Item key={one.key} one={one} name={nameOf(one.key)} depth={depth} isNext={before + at === next} isOpen={place === "" && total <= FEW} moves={movesOf(one.key)} over={over?.key === one.key ? over : undefined} isElsewhere={isElsewhere} />
      ))}
      {end < total &&
        (end < most && last ? (
          <Part place={place} after={last.key} before={end} most={most} depth={depth} next={next} onMore={onMore} wasShown={isWantedShown} isElsewhere={isElsewhere} />
        ) : (
          <Rest at={isWantedShown ? null : wanted} beside={places} left={total - end} depth={depth} onMore={() => onMore(end)} />
        ))}
      {place === "" && total === 0 && <li className="soft empty">There are no pages yet.</li>}
    </>
  );
}

/** What is not shown of a place: how many, and still the one that leads to the page that is read. */
function Rest({ at, beside, left, depth, onMore }: { at: string | null; beside: readonly Listed[]; left: number; depth: number; onMore: () => void }) {
  const { one } = usePlace(at);
  const more = left - (one ? 1 : 0);
  return (
    <>
      {one && <Item one={one} name={namesIn([...beside.filter(({ key }) => key !== one.key), one])(one.key)} depth={depth} />}
      {more > 0 && (
        <li>
          <button type="button" className="nav rest" onClick={onMore}>
            <Deep depth={depth} />
            {more.toLocaleString("en-GB")} more
          </button>
        </li>
      )}
    </>
  );
}

type ItemOwn = { one: Listed; name: string; depth: number; isNext?: boolean; isOpen?: boolean; moves?: Moves | undefined; over?: Over | undefined; isElsewhere?: boolean };

function Item({ one: { key, page, below, is_collection }, name, depth, isNext = false, isOpen = false, moves, over, isElsewhere = false }: ItemOwn) {
  const { place, link } = useGoing();
  const here = hereOf(place);
  const isAbove = here?.startsWith(`${key}/`) ?? false;
  // The pages of a collection are the rows of its views.
  const hasInside = below > 0 && !is_collection;
  const [isShown, setShown] = useState(isAbove || isOpen);
  // Whoever comes to a folder further in sees where it stands, and can still close what is around it.
  const [wasAbove, setWasAbove] = useState(isAbove);
  if (isAbove !== wasAbove) {
    setWasAbove(isAbove);
    if (isAbove) setShown(true);
  }
  const own = useRef<HTMLLIElement>(null);
  useEffect(() => {
    if (isNext) own.current?.querySelector("a")?.focus({ preventScroll: false });
  }, [isNext]);
  const menu = useRowMenu({ key, name, isFolder: !page?.opens }, () => setShown(true));
  return (
    <li ref={own} {...moves}>
      <Row look={lookOf(key, page)} name={name} depth={depth} inside={hasInside ? { isShown, onTurn: () => setShown(!isShown) } : undefined} {...link(OWN[key] ?? addressOf(key, page))} isHere={here === key && !isElsewhere} isMovable={moves !== undefined && page?.id !== undefined} {...menu} />
      {isShown && hasInside && <Places place={key} depth={depth + 1} isElsewhere={isElsewhere} />}
      {/* Last, because the row itself is measured as the first. */}
      {over && <DropLine isAfter={over.isAfter} />}
    </li>
  );
}

/** What stands in Company. Factkeep itself reads these places, so they stay where they are. */
const FIXED: readonly string[] = [COMPANY, POLICIES, MANDATED, KIND, VIEWED, SKILLS];

/** The dots, the plus and the right click of a row. All of them open the one menu of the list. */
export function useRowMenu(one: OnePlace, onNew?: () => void) {
  const open = usePlaceMenu();
  const { role } = useSpace().me;
  const { newPage } = useOpening();
  const { go } = useGoing();
  const { key, name } = one;
  const asked = { ...one, isFixed: one.isFixed ?? FIXED.includes(key), isMandate: isMandate(key) };
  const makes = ({ altKey }: { altKey: boolean }) => {
    // A mandate begins with a sentence, and stands in the list only after a yes.
    if (key === MANDATED || isMandate(key)) return go("/trust?new");
    onNew?.();
    newPage(key, { isAtOnce: altKey });
  };
  return {
    more: (
      <>
        <SignButton
          isInRow
          sign="dots"
          name={`More for ${name}`}
          aria-haspopup="menu"
          onClick={({ currentTarget }) => {
            // The button goes when the mouse leaves its row, so the menu keeps only the place where it was.
            const { left, bottom } = currentTarget.getBoundingClientRect();
            open({ ...asked, at: { x: left, y: bottom + 2 }, back: currentTarget.closest("li")?.querySelector("a") ?? null });
          }}
        />
        {role !== "read" && onNew && <SignButton isInRow sign="plus" name={key === MANDATED ? "New mandate" : `New page in ${name}`} onClick={makes} />}
      </>
    ),
    onMenu: (event: MouseEvent<HTMLElement>) => {
      event.preventDefault();
      const link = event.currentTarget.querySelector("a");
      // The key for a menu has no place of its own.
      const isByKey = event.clientX === 0 && event.clientY === 0;
      open({ ...asked, at: isByKey ? link : { x: event.clientX, y: event.clientY }, back: link });
    },
  };
}

const NAMES: Readonly<Record<string, string>> = { [COMPANY]: "Handbook", [POLICIES]: "Policies", [MANDATED]: "Mandates", [KIND]: "Kinds", [VIEWED]: "Views", [SKILLS]: "Skills" };
/** What holds for everybody: the handbook, the policies, the mandates, and what every agent can do. Policies and mandates
 * stand there before the first of them, because this is where one makes them. */
export function Company() {
  const { value } = useAnswer<Answer>(placesIn(""));
  const kinds = useAnswer<{ kinds: KindAtSide[] }>(KINDS);
  const views = useAnswer<ViewList>(VIEWS);
  if (!value) return null;
  const shown = FIXED.flatMap((key) => {
    const one = value.places.find((one) => one.key === key);
    // A server that knows no kinds has at most a folder of this name.
    if (key === KIND && !kinds.value) return one && isUnknown(kinds.why) ? [one] : [];
    // Nobody makes a view here, so without one there is nothing to open. What lies there can be a draft that this person
    // may not see, so only the list of the server counts.
    if (key === VIEWED) return views.value?.views.length || one?.page ? [{ key, page: one?.page ?? null, below: 0, is_collection: false, written: null } satisfies Listed] : [];
    return one ? [one] : key in OWN ? [{ key, page: null, below: 0, is_collection: false, written: null } satisfies Listed] : [];
  });
  return (
    <>
      <h2>Company</h2>
      <ul>
        {shown.map((one) => one.key === KIND && kinds.value ? <Kinds key={KIND} all={kinds.value.kinds} /> : one.key === VIEWED ? <Views key={VIEWED} name={one.page?.title ?? NAMES[VIEWED]!} /> : (
          <Item key={one.key} one={one} name={one.page?.title ?? NAMES[one.key] ?? one.key} depth={0} />
        ))}
      </ul>
    </>
  );
}

/** One row for all views. No page begins in here, so there is nothing to press but the way to them. */
function Views({ name }: { name: string }) {
  const { place, link } = useGoing();
  return (
    <li>
      <Row look={lookOf(VIEWED, null)} name={name} {...link(folderAddress(VIEWED))} isHere={hereOf(place) === VIEWED} />
    </li>
  );
}

/** What a row says of each kind. Those that Factkeep brings keep their name and stay. */
export const kindRows = (all: readonly KindAtSide[]) =>
  all.map(({ key, name, icon, color, from }) => ({ key, name, look: lookOf(key, { ...(icon !== undefined && { icon }), ...(color !== undefined && { color }) }), isFixed: from === "factkeep" }));

/** All kinds of pages, and each of them below. What a new page begins with and the views of a kind are no pages to read,
 * so they do not stand here. */
function Kinds({ all }: { all: readonly KindAtSide[] }) {
  const { place, link } = useGoing();
  const here = hereOf(place);
  const [isShown, setShown] = useState(here?.startsWith(`${KIND}/`) ?? false);
  return (
    <li>
      <Row look={lookOf(KIND, null)} name="Kinds" inside={all.length ? { isShown, onTurn: () => setShown(!isShown) } : undefined} {...link(OWN[KIND]!)} isHere={here === KIND} />
      {isShown && (
        <ul>
          {kindRows(all).map((one) => (
            <Kind key={one.key} one={one} isHere={here === one.key} />
          ))}
        </ul>
      )}
    </li>
  );
}

function Kind({ one, isHere }: { one: ReturnType<typeof kindRows>[number]; isHere: boolean }) {
  const { link } = useGoing();
  const menu = useRowMenu({ key: one.key, name: one.name, isFolder: false, isFixed: one.isFixed });
  return (
    <li>
      <Row look={one.look} name={one.name} depth={1} {...link(folderAddress(one.key))} isHere={isHere} {...menu} />
    </li>
  );
}
