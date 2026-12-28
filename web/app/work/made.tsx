import { useEffect, useRef, useState } from "react";

import type { Called, Found, Places } from "../../client/shapes.ts";
import { Choosing, type Choice } from "../../design/choosing.tsx";
import { Tile } from "../../design/tile.tsx";
import { lookOf } from "../looks.ts";
import { calledOf, foundBy, pageOf, placesIn } from "../questions.ts";
import { useAnswer, useTelling } from "../using.tsx";
import { nameFrom, nameOf, placeName, sentence } from "../words.ts";
import type { Do } from "./doing.ts";
import { PageLink } from "./map.tsx";
import { above, below, type Made } from "./says.ts";

/** Nobody waits for the answer to half a word. */
const PAUSE = 150;
const STAYS = "stays";

/** What the pages are called that lie above these places. */
export function useNames(all: readonly (string | undefined)[]): (page: string) => string {
  const pages = [...new Set(all.flatMap((key) => (key && above(key) ? [above(key)] : [])))].sort();
  const { value } = useAnswer<Called>(calledOf(pages));
  return (page) => value?.names[page] ?? placeName(page);
}

type Own = {
  all: readonly Made[];
  run: string;
  /** Whether some step is still open. After the last one a place is no choice, and the page goes there at once. */
  isOpen: boolean;
  /** Whether this person may choose a place. */
  mayPlace: boolean;
  act: Do;
};

/** What a work made, and where each of it belongs. */
export function WhatItMade({ all, run, isOpen, mayPlace, act }: Own) {
  const nameOfPage = useNames(all.map(({ what, place, is_draft }) => (is_draft ? place : what.key)));
  if (!all.length) return null;
  return (
    <div className="outs" role="group" aria-label="What it made">
      <b>What it made</b>
      {all.map((one) => (
        <OneMade key={one.what.key} one={one} run={run} isOpen={isOpen} mayPlace={mayPlace} act={act} nameOfPage={nameOfPage} />
      ))}
    </div>
  );
}

function OneMade({ one, run, isOpen, mayPlace, act, nameOfPage }: Omit<Own, "all"> & { one: Made; nameOfPage: (page: string) => string }) {
  const { what, title, by, is_draft: isDraft, place, why } = one;
  const isFree = isDraft && mayPlace;
  const to = place === undefined ? undefined : above(place);
  const says = !isOpen || place === undefined ? "Stays with this work" : `Goes to ${to ? nameOfPage(to) : title}`;
  const its = above(what.key);
  return (
    <div className="out">
      <Tile look={lookOf(what.key, {})} />
      <span className="on">
        <PageLink page={what.key} version={what.version}>
          {title}
        </PageLink>
        <span className="soft">
          {by && <bdi>{nameOf(by)}</bdi>}
          {isDraft && isOpen && place !== undefined && (by ? ", draft" : "draft")}
        </span>
      </span>
      <span className="ow">
        {isFree ? (
          <Place one={one} run={run} says={isOpen ? says : "Put it somewhere"} isOpen={isOpen} act={act} />
        ) : isDraft ? (
          <span className="soft">{says}</span>
        ) : (
          its && (
            <>
              In <PageLink page={its}>{nameOfPage(its)}</PageLink>
            </>
          )
        )}
      </span>
      {why && <p className="soft">{sentence(why)}</p>}
    </div>
  );
}

function Place({ one, run, says, isOpen: isChoice, act }: { one: Made; run: string; says: string; isOpen: boolean; act: Do }) {
  const { say } = useTelling();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  const [words, setWords] = useState("");
  const [asked, setAsked] = useState("");
  useEffect(() => {
    const timer = setTimeout(() => setAsked(words.trim()), PAUSE);
    return () => clearTimeout(timer);
  }, [words]);
  const { value } = useAnswer<Found | Places>(!isOpen ? null : asked ? foundBy(asked) : placesIn(""));
  const { what, title, place } = one;
  const now = place === undefined ? undefined : above(place);
  const pages: Choice[] = !value ? [] : "found" in value ? value.found.map((page) => choice(page.key, page)) : value.places.flatMap(({ key, page }) => (page?.opens ? [choice(key, page)] : []));
  function choice(key: string, page: { title: string; icon?: string }): Choice {
    return { id: `page ${key}`, name: page.title, says: above(key) ? placeName(above(key)) : "", look: lookOf(key, page), isChosen: key === now };
  }
  const choose = async (id: string) => {
    const to = id === STAYS ? undefined : id.slice("page ".length);
    // Afterwards nothing is to be done for one that stays.
    if (isChoice || to !== undefined) {
      const name = place?.split("/").at(-1) ?? nameFrom(title);
      await act("run.place", { run, result: what.key, saw: what.version, ...(to !== undefined && { place: below(to, name) }) });
      const page = pages.find((one) => one.id === id);
      if (!isChoice && page) say({ says: `It is in ${page.name} now.` });
    }
    setOpen(false);
    setWords("");
  };
  return (
    <>
      <button ref={button} type="button" className="line" aria-label={`${title}: ${says}`} aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        {says}
      </button>
      <Choosing
        name={isChoice ? "Where does it go after the yes?" : "Where does it go?"}
        hint="Find a page"
        at={() => button.current}
        isOpen={isOpen}
        onClose={() => setOpen(false)}
        words={words}
        onWords={setWords}
        all={[...(asked ? [] : [{ id: STAYS, name: "Stays with this work", sign: "list" as const, isChosen: place === undefined }]), ...pages]}
        onChoose={choose}
      />
    </>
  );
}

/** What is old when a result goes to its place. */
export const touchedByPlace = (all: readonly Made[]): string[] => all.flatMap(({ what, place }) => [pageOf(what.key), ...(place ? [placesIn(above(place))] : [])]);
