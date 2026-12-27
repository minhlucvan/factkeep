import { useState } from "react";

import type { Places as Answer } from "../../client/shapes.ts";
import { Deep, Row } from "../../design/row.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { folderAddress, placeIn, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { namesIn } from "../words.ts";

type Listed = Answer["places"][number];

/** What is no text, such as a table or an image, has a page of its own. */
export const addressOf = (key: string, page: { opens: boolean } | null): string => (page && !page.opens ? `/w/${key}` : `/pages/${key}`);

/** The pages that hold for everybody. */
const COMPANY = "handbook";
/** What everybody and every agent can do. */
const SKILLS = "skills";
/** What is no page of the space: "Company" and "Skills" have a place of their own at the side, and agents stand under
 * "People and agents". */
export const isApart = (key: string): boolean => key === COMPANY || key === SKILLS || key === "agents";

/** So many are shown of an open place at first, so that one does not push all others away, and so many more at a press. The
 * first place is the list itself, and the server gives that many at once. */
const [FIRST, FURTHER, PART] = [8, 40, 200];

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

type PartOwn = { place: string; after: string; before: number; most: number; depth: number; next: number; onMore: (from: number) => void };

/** One answer of the server, and after it the next one, as long as more are wanted. */
function Part({ place, after, before, most, depth, next, onMore }: PartOwn) {
  const { value } = useAnswer<Answer>(placesIn(place, after));
  if (!value) return null;
  const { places, total } = value;
  // A few more take less room than the words that say so.
  const isAll = before + places.length >= total && places.length <= most - before + 2;
  const shown = isAll ? places : places.slice(0, most - before);
  const end = before + shown.length;
  const nameOf = namesIn(places);
  const last = places.at(-1);
  return (
    <>
      {shown.map((one, at) => (place === "" && isApart(one.key) ? null : <Item key={one.key} one={one} name={nameOf(one.key)} depth={depth} isNext={before + at === next} />))}
      {end < total &&
        (end < most && last ? (
          <Part place={place} after={last.key} before={end} most={most} depth={depth} next={next} onMore={onMore} />
        ) : (
          <li>
            <button type="button" className="to more" onClick={() => onMore(end)}>
              <Deep depth={depth} />
              {(total - end).toLocaleString("en-GB")} more
            </button>
          </li>
        ))}
      {place === "" && total === 0 && <li className="soft none">There are no pages yet.</li>}
    </>
  );
}

function Item({ one: { key, page, below }, name, depth, isNext = false }: { one: Listed; name: string; depth: number; isNext?: boolean }) {
  const { place, link } = useGoing();
  const here = placeIn(place.path, place.query);
  const isAbove = here?.startsWith(`${key}/`) ?? false;
  const [isShown, setShown] = useState(isAbove);
  // Whoever comes to a folder further in sees where it stands, and can still close what is around it.
  const [wasAbove, setWasAbove] = useState(isAbove);
  if (isAbove !== wasAbove) {
    setWasAbove(isAbove);
    if (isAbove) setShown(true);
  }
  return (
    <li ref={isNext ? takeKeyboard : undefined}>
      <Row look={lookOf(key, page)} name={name} depth={depth} inside={below > 0 ? { isShown, onTurn: () => setShown(!isShown) } : undefined} {...link(addressOf(key, page))} isHere={here === key} />
      {isShown && below > 0 && <Places place={key} depth={depth + 1} />}
    </li>
  );
}

const takeKeyboard = (it: HTMLLIElement | null): void => it?.querySelector("a")?.focus({ preventScroll: false });

/** The space itself, and below it what stands in it. */
export function Whole() {
  const { me } = useSpace();
  const { place, link } = useGoing();
  const [isShown, setShown] = useState(true);
  const { value } = useAnswer<Answer>(placesIn(""));
  const hasPages = value !== undefined && (value.total > value.places.length || value.places.some(({ key }) => !isApart(key)));
  return (
    <>
      <Row
        look={LOOKS.space}
        name={me.title}
        inside={hasPages ? { isShown, onTurn: () => setShown(!isShown) } : undefined}
        {...link("/pages")}
        isHere={place.path === "/pages" && !place.query.has("find") && !place.query.has("in")}
      />
      {(isShown || !hasPages) && <Places place="" depth={1} />}
    </>
  );
}

/** A folder with a view, as soon as something stands in it. */
export function Skills() {
  const { place, link } = useGoing();
  const { value } = useAnswer<Answer>(placesIn(""));
  const one = value?.places.find(({ key }) => key === SKILLS);
  if (!one) return null;
  return <Row look={lookOf(SKILLS, one.page)} name={one.page?.title ?? "Skills"} {...link(folderAddress(SKILLS))} isHere={place.query.get("in") === SKILLS} />;
}

export function Handbook() {
  const { value } = useAnswer<Answer>(placesIn(""));
  const one = value?.places.find(({ key }) => key === COMPANY);
  if (!one || !value) return null;
  return (
    <>
      <h2>Company</h2>
      <ul>
        <Item one={one} name={namesIn(value.places)(COMPANY)} depth={0} />
      </ul>
    </>
  );
}
