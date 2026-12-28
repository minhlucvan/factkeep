import { useEffect, useRef, useState } from "react";

import type { Called, Found, PageStepsRead, Rows, RunList, RunStory } from "../../client/shapes.ts";
import { Choosing } from "../../design/choosing.tsx";
import { Tile } from "../../design/tile.tsx";
import { usePlace } from "../place.ts";
import { ALL_WORK, calledOf, EVERY_PAGE, foundBy, keptSteps, pageOf, placesIn, runOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { nameFrom, nameOf, placeName, sentence } from "../words.ts";
import type { Do } from "./doing.ts";
import { PageLink } from "./map.tsx";
import { lookOfResult, placesFor } from "./places.ts";
import { above, below, hasYesAhead, type Made } from "./says.ts";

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
  /** Whether some step is still open. */
  isOpen: boolean;
  /** Whether this person may choose a place for what a yes is still about. */
  mayPlace: boolean;
  act: Do;
};

/** What a work made, and where each of it belongs. */
export function WhatItMade({ all, run, isOpen, mayPlace, act }: Own) {
  const nameOfPage = useNames(all.map(({ what, place, is_draft }) => (is_draft ? place : what.key)));
  const { me } = useSpace();
  const { value: story } = useAnswer<RunStory>(runOf(run));
  const { value: kept } = useAnswer<{ value: { _steps?: PageStepsRead } }>(story ? keptSteps(story.playbook.key, story.playbook.version) : null);
  if (!all.length) return null;
  const mayApprove = me.role === "approve" || me.role === "manage";
  /** Whether the place is a choice for the yes that comes. After that the page goes there at once, which is a yes itself. */
  const isAhead = (key: string) => isOpen && hasYesAhead(story?.steps ?? [], kept?.value._steps?.steps, key);
  return (
    <div className="outs" role="group" aria-label="What it made">
      <b>What it made</b>
      {all.map((one) => (
        <OneMade key={one.what.key} one={one} run={run} isAhead={isAhead(one.what.key)} mayPlace={mayPlace} mayApprove={mayApprove} act={act} nameOfPage={nameOfPage} />
      ))}
    </div>
  );
}

type OneOwn = Omit<Own, "all" | "isOpen"> & { one: Made; isAhead: boolean | undefined; mayApprove: boolean; nameOfPage: (page: string) => string };

function OneMade({ one, run, isAhead, mayPlace, mayApprove, act, nameOfPage }: OneOwn) {
  const { what, title, by, is_draft: isDraft, place, why } = one;
  const { one: listed } = usePlace(isDraft ? null : what.key);
  // Nothing is offered before it is known what a press would do.
  const isFree = isDraft && mayPlace && (isAhead || (isAhead === false && mayApprove));
  const goes = isAhead !== false && place !== undefined;
  const to = place === undefined ? undefined : above(place);
  const says = !goes ? "Stays with this work" : `Goes to ${to ? nameOfPage(to) : "the top of the space"}`;
  const its = above(what.key);
  return (
    <div className="out">
      <Tile look={lookOfResult(what.key, listed?.page ?? {})} />
      <span className="on">
        <PageLink page={what.key} version={what.version}>
          {title}
        </PageLink>
        <span className="soft">
          {by && <bdi>{nameOf(by)}</bdi>}
          {isDraft && goes && (by ? ", draft" : "draft")}
        </span>
      </span>
      <span className="ow">
        {isFree ? (
          <Place one={one} run={run} says={isAhead ? says : "Put it somewhere"} isOpen={isAhead === true} act={act} />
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
  const { value: every } = useAnswer<Rows>(isOpen ? EVERY_PAGE : null);
  const { value: work } = useAnswer<RunList>(isOpen ? ALL_WORK : null);
  const { value: found } = useAnswer<Found>(isOpen && asked ? foundBy(asked) : null);
  const { what, title, place } = one;
  const now = place === undefined ? undefined : above(place);
  const listed = every?.groups.flatMap(({ rows }) => rows) ?? [];
  // Nothing is offered before it is known what lists work.
  const pages = !work || !every ? [] : placesFor(asked ? (found?.found.map(({ checked: _, ...page }) => ({ ...page, fields: {} })) ?? []) : listed, work.runs, now, listed);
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
