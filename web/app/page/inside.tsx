import { useRef } from "react";

import type { WorkPage } from "../../client/handed.ts";
import type { Journal, JournalEntry, PageSteps, Places } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { calledIn, isCollection, type Rows } from "../folder/index.tsx";
import { addressOf, isApart, Waiting } from "../frame/index.tsx";
import { rowsOf, Said, TONES, type JournalRow } from "../journal/index.tsx";
import { lookOf } from "../looks.ts";
import { useParts } from "../parts.ts";
import { folderAddress, journalOf, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, many, namesIn, parents, whyOf } from "../words.ts";
import { HowTheWorkRuns } from "../work/index.tsx";
import { beginPage } from "./making.ts";

/** Whether this page is that of a space: one of the first places, with other pages in it that no view shows. Pages that
 * have values stay in a table, because here nobody would see the values. The page of a piece
 * of work is no space, whatever lies in it. */
export const isSpace = (key: string, rows: Rows, work?: WorkPage | null): boolean => !work && parents(key).length === 0 && !isApart(key) && rows.all > 0 && !isCollection(rows) && !rows.columns.some((one) => !one.empty && calledIn(one));

/** Whether the pages below stand in a table, which needs the room. Names alone do not. */
export const standsInTable = (key: string, rows: Rows): boolean => rows.all > 0 && !isSpace(key, rows) && rows.columns.some((one) => !one.empty && calledIn(one) !== "");

type Asked<Value> = { value?: Value | undefined; why?: unknown };
/** Whether a page is a list: by a view or a property of its own, or because work stands in it. The two answers come one after the
 * other, so until both are here nobody can say no, and the answer is `undefined`. One that was refused says nothing. */
export function isListOf(below: Asked<Rows>, steps: Asked<Pick<PageSteps, "is_list">>): boolean | undefined {
  if ((below.value && isCollection(below.value)) || steps.value?.is_list === true) return true;
  return [below, steps].every(({ value, why }) => value !== undefined || why !== undefined) ? false : undefined;
}

/** Where all pages of a space stand in one table, with filters and views. */
export const tableAddress = (key: string, { view }: Rows): string => folderAddress(key, [["view", view.id || view.name]]);

/** What a space has below its own words: how its work runs, its pages and what was done in it. With `isNamed` its words
 * have a line for each page already. */
export function InsideSpace({ place, isNamed }: { place: string; isNamed: boolean }) {
  return (
    <>
      <HowTheWorkRuns within={place} />
      {!isNamed && <Pages place={place} />}
      <Done place={place} />
    </>
  );
}

function Pages({ place }: { place: string }) {
  const space = useSpace();
  const { link, go } = useGoing();
  const { tell } = useTelling();
  const { value, why } = useAnswer<Places>(placesIn(place));
  const isBusy = useRef(false);
  if (!value) return <Waiting why={why} />;
  const nameOf = namesIn(value.places);
  const left = value.total - value.places.length;
  const add = async () => {
    if (isBusy.current) return;
    isBusy.current = true;
    try {
      const { key, why } = await beginPage(space, "page", place);
      go(folderAddress(key));
      if (why !== undefined) tell(whyOf(why));
    } catch (error) {
      tell(whyOf(error));
    }
    isBusy.current = false;
  };
  return (
    <section className="panel inside" aria-labelledby="inside">
      <h3 id="inside">Pages</h3>
      <ul>
        {value.places.map(({ key, page, below, is_collection: isList }) => {
          const { href, onOpen } = link(addressOf(key, page));
          const says = (!isList && page?.about) || (below > 0 ? many(below, "page") : "");
          return (
            <li key={key}>
              <a className="ln" href={href} onClick={onOpen}>
                <Tile look={lookOf(key, page)} />
                <b>
                  <bdi>{nameOf(key)}</bdi>
                </b>
                <span className="x soft">
                  <bdi>{says}</bdi>
                </span>
              </a>
            </li>
          );
        })}
      </ul>
      {left > 0 && <p className="soft">{`${many(left, "more page", "more pages")} at the side`}</p>}
      {space.me.role !== "read" && (
        <button type="button" className="more" onClick={() => void add()}>
          + New page
        </button>
      )}
    </section>
  );
}

const lies = (place: string, key: string | null | undefined): boolean => key === place || (key?.startsWith(`${place}/`) ?? false);
/** What was done with a page of this space, or under one. */
export const isIn = (place: string, { pages = [], under }: Pick<JournalEntry, "pages" | "under">): boolean => lies(place, under) || pages.some(({ key }) => lies(place, key));

/** So many acts are shown at first. */
const FEW = 5;
/** The server gives the acts of all spaces together, so a few parts more are read until enough of this one are here. */
const FURTHER = 3;

function Done({ place }: { place: string }) {
  const { me } = useSpace();
  const inside = (parts: readonly Journal[]) => parts.flatMap(({ entries }) => entries).filter((one) => isIn(place, one));
  const { parts, why, more, isAsking } = useParts<Journal>(
    (next) => journalOf(null, next),
    (parts, wanted) => inside(parts).length < FEW * wanted && parts.length < wanted + FURTHER,
  );
  if (!parts) return <Waiting why={why} />;
  const rows = rowsOf(inside(parts), me.name, !more);
  return (
    <section aria-labelledby="done-here">
      <h2 id="done-here" className="ways-here">
        Journal
      </h2>
      <div className="panel inside">
        <ul>
          {rows.map((row) => (
            <Act key={row.id} row={row} />
          ))}
        </ul>
        {!rows.length && <p className="soft">{more ? "Nothing in the last days." : "Nothing written yet."}</p>}
        {more && (
          <button type="button" className="more" disabled={isAsking} onClick={more}>
            Show older
          </button>
        )}
      </div>
    </section>
  );
}

function Act({ row }: { row: JournalRow }) {
  const { link } = useGoing();
  const { href, onOpen } = link(row.to);
  return (
    <li>
      <a className="ln" href={href} onClick={onOpen}>
        <Label tone={TONES[row.kind]}>{row.kind}</Label>
        <span className="x">
          <Said words={row.sentence} />
        </span>
        <time className="soft r" dateTime={row.at}>
          {ago(Date.parse(row.at), Date.now())}
        </time>
      </a>
    </li>
  );
}
