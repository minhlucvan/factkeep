import { useEffect, useRef, useState } from "react";

import type { Places as Answer, Page as PageShown, PageAt } from "../../client/shapes.ts";
import { Deep, DropLine, Row } from "../../design/row.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { belowOf, besidesOf, FAVOURITES, folderAddress, pageOf, placeIn, placesIn } from "../questions.ts";
import { usePlace } from "../place.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { namesIn, whyOf } from "../words.ts";
import { useOrdering, type Moves, type Over } from "./ordering.ts";
import { PageMenu } from "./tools.tsx";

type Listed = Answer["places"][number];

/** What is no text, such as a table or an image, has a page of its own. */
export const addressOf = (key: string, page: { opens: boolean } | null): string => (page && !page.opens ? `/w/${key}` : `/pages/${key}`);

/** The pages that hold for everybody. */
const COMPANY = "handbook";
/** What everybody and every agent can do. */
const SKILLS = "skills";
/** What people want from agents. Its page is a list of its own, which leads to all that lies here. */
const POLICIES = "policies";
/** What is no page of the space: "Company" and "Skills" have a place of their own at the side, and agents stand under
 * "People and agents". */
export const isApart = (key: string): boolean => [COMPANY, POLICIES, SKILLS, "agents"].includes(key);
/** Where the way at the top leads for a place above. */
export const wayTo = (key: string): string => (key === POLICIES ? "/trust" : folderAddress(key));

/** So many are shown of an open place at first, so that one does not push all others away, and so many more at a press. The
 * first place is the list itself, and the server gives that many at once. */
const [FIRST, FURTHER, PART] = [8, 40, 200];
/** So few first places begin open. More of them would push the others out of sight, and ask the server for each. */
const FEW = 8;

/** What stands in one place. `""` is the first of all. */
export function Places({ place, depth }: { place: string; depth: number }) {
  const [most, setMost] = useState(place ? FIRST : PART);
  // After a press for more, the keyboard goes on with the first one that is new.
  const [next, setNext] = useState(-1);
  const more = (from: number) => {
    setNext(from);
    setMost(from + (place ? FURTHER : PART));
  };
  return (
    <ul>
      <Part place={place} after="" before={0} most={most} depth={depth} next={next} onMore={more} />
    </ul>
  );
}

type PartOwn = { place: string; after: string; before: number; most: number; depth: number; next: number; onMore: (from: number) => void; wasShown?: boolean };

/** Which of the pages in this place leads to the page that is read, or is it. */
const towards = (place: string, here: string | null): string | null => {
  const start = place && `${place}/`;
  if (!here?.startsWith(start) || here === place) return null;
  const key = start + here.slice(start.length).split("/")[0];
  return key === start || (place === "" && isApart(key)) ? null : key;
};

/** One answer of the server, and after it the next one, as long as more are wanted. */
function Part({ place, after, before, most, depth, next, onMore, wasShown = false }: PartOwn) {
  const { value } = useAnswer<Answer>(placesIn(place, after));
  // A few more take less room than the words that say so.
  const isAll = value !== undefined && before + value.places.length >= value.total && value.places.length <= most - before + 2;
  const nameOf = namesIn(value?.places ?? []);
  const isHere = ({ key }: Listed, at: number) => (isAll || at < most - before) && !(place === "" && isApart(key));
  const { shown, over, movesOf } = useOrdering({ place, after, all: value?.places, isHere, nameOf, isTop: before === 0 });
  const { place: address } = useGoing();
  const wanted = towards(place, placeIn(address.path, address.query));
  const isWantedShown = wasShown || wanted === null || shown.some(([{ key }]) => key === wanted);
  if (!value) return null;
  const { places, total } = value;
  const end = before + (isAll ? places.length : Math.min(places.length, most - before));
  const last = places.at(-1);
  return (
    <>
      {shown.map(([one, at]) => (
        <Item key={one.key} one={one} name={nameOf(one.key)} depth={depth} isNext={before + at === next} isOpen={place === "" && total <= FEW} moves={movesOf(one.key)} over={over?.key === one.key ? over : undefined} />
      ))}
      {end < total &&
        (end < most && last ? (
          <Part place={place} after={last.key} before={end} most={most} depth={depth} next={next} onMore={onMore} wasShown={isWantedShown} />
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

function Item({ one: { key, page, below }, name, depth, isNext = false, isOpen = false, moves, over }: { one: Listed; name: string; depth: number; isNext?: boolean; isOpen?: boolean; moves?: Moves | undefined; over?: Over | undefined }) {
  const { place, link } = useGoing();
  const here = placeIn(place.path, place.query);
  const isAbove = here?.startsWith(`${key}/`) ?? false;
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
  // In a low window it can stand further down. What is in sight already does not move.
  const isRead = here === key;
  useEffect(() => {
    if (isRead) own.current?.querySelector("a")?.scrollIntoView({ block: "nearest" });
  }, [isRead]);
  return (
    <li ref={own} {...moves}>
      <Row look={lookOf(key, page)} name={name} depth={depth} inside={below > 0 ? { isShown, onTurn: () => setShown(!isShown) } : undefined} {...link(addressOf(key, page))} isHere={isRead} isMovable={moves !== undefined && page?.id !== undefined} more={<RowMenu at={key} name={name} opens={page?.opens ?? false} />} />
      {isShown && below > 0 && <Places place={key} depth={depth + 1} />}
      {/* Last, because the row itself is measured as the first. */}
      {over && <DropLine isAfter={over.isAfter} />}
    </li>
  );
}

/** What one can do with a page from the side. It asks for the page only when it opens. */
function RowMenu({ at, name, opens }: { at: string; name: string; opens: boolean }) {
  const space = useSpace();
  const { place, go } = useGoing();
  const { say, tell } = useTelling();
  const [isOpen, setOpen] = useState(false);
  const { value: page, why } = useAnswer<PageShown>(isOpen && opens ? pageOf(at) : null);
  const above = at.split("/").slice(0, -1).join("/");
  const touched = [placesIn(above, ""), besidesOf(at), pageOf(at), belowOf(above), FAVOURITES];
  const now = placeIn(place.path, place.query) ?? "";
  const trash = async (saw: number) => {
    try {
      const { version } = await space.act<PageAt>("/v1/do/page.trash", { key: at, saw }, touched);
      const wasHere = now === at;
      if (wasHere) go(above ? folderAddress(above) : "/today");
      say({ says: "In the trash.", undo: () => void bringBack(version, wasHere) });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  // The server refuses if someone else changed the page meanwhile, and says so.
  const bringBack = async (saw: number, wasHere: boolean) => {
    try {
      await space.act("/v1/do/page.restore", { key: at, saw }, touched);
      if (wasHere) go(folderAddress(at));
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const { me } = space;
  const reason = me.role === "read" ? "You can read this page, but not change it." : !opens ? "There is no text here that could go to the trash." : why !== undefined ? whyOf(why) : page && !page.writes ? "You can read this page, but not change it." : undefined;
  const file = page?.from_file;
  const more = reason ? [] : [{ id: "trash", name: "Move to the trash", sign: "trash" as const, isOff: !page, ...(file && { says: `Its file ${file.path} goes to the trash of that computer too` }) }];
  return <PageMenu of={name} more={more} {...(reason && { says: reason })} onOpen={setOpen} onMore={() => page && void trash(page.newest)} />;
}

/** A folder with a view, as soon as something stands in it. */
export function Skills() {
  const { place, link } = useGoing();
  const { value } = useAnswer<Answer>(placesIn(""));
  const one = value?.places.find(({ key }) => key === SKILLS);
  if (!one) return null;
  return <Row look={lookOf(SKILLS, one.page)} name={one.page?.title ?? "Skills"} {...link(folderAddress(SKILLS))} isHere={place.query.get("in") === SKILLS} />;
}

/** What holds for everybody: the handbook, as soon as there is one, and the policies with what always needs a person. */
export function Handbook() {
  const { place, link } = useGoing();
  const { value } = useAnswer<Answer>(placesIn(""));
  const one = value?.places.find(({ key }) => key === COMPANY);
  const here = placeIn(place.path, place.query);
  if (!value) return null;
  return (
    <>
      <h2>Company</h2>
      {one && (
        <ul>
          <Item one={one} name={namesIn(value.places)(COMPANY)} depth={0} isOpen={value.total <= FEW} />
        </ul>
      )}
      <Row look={LOOKS.trust} name="Policies and mandates" {...link("/trust")} isHere={place.path === "/trust" || place.path.startsWith("/trust/") || here === POLICIES || (here?.startsWith(`${POLICIES}/`) ?? false)} />
    </>
  );
}
