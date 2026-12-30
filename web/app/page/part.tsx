import { useRef, useState, type ReactNode } from "react";

import type { Places } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Below, leadsTo, queryIn, SHOWS, wantsView, type Links, type PartOf } from "../folder/index.tsx";
import { addressOf, isApart, Waiting } from "../frame/index.tsx";
import { lookOf } from "../looks.ts";
import { useNewPage } from "../new-page.tsx";
import { usePlace } from "../place.ts";
import { folderAddress, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { GONE, namesIn, parents, placeName, whyOf } from "../words.ts";
import { coming } from "../on-need.ts";
import { beginPage, ownPage } from "./making.ts";

/** What a person can do with a part where they may write. Each says whether it did something. */
export type PartActs = {
  change: (what: Partial<PartOf>) => boolean;
  move: (by: -1 | 1) => boolean;
  /** Takes it off, and gives the way back. */
  off: () => (() => void) | undefined;
};
type Own = { part: PartOf; page: string; links: Links; acts?: PartActs | undefined };

const useTasks = coming(() => import("../tasks/index.tsx"));
const useViews = coming(() => import("../views/index.tsx"));

/** A table, tasks, pages or a view that stand in the text of a page. It shows what belongs to a place, and keeps nothing
 * itself. */
export function PartOfPage(own: Own) {
  return own.part.show === "view" ? <ViewPart {...own} /> : <PlacePart {...own} />;
}

/** A view has its own name, settings and menu, and only its answer knows whether this person may see it. */
function ViewPart({ part, page, links, acts }: Own) {
  const { say, tell } = useTelling();
  const view = leadsTo(part, page, links);
  const { part: views, why } = useViews(view !== null);
  if (view === null) return <p className="soft">{GONE}</p>;
  if (!views) return why === undefined ? <Waiting why={undefined} /> : <p role="alert">The view did not come. Load the page again.</p>;
  const move = (by: -1 | 1) => void (acts?.move(by) || tell(AT_END));
  const off = () => {
    const undo = acts?.off();
    if (undo) say({ says: "Taken off this page. The view stays.", undo });
  };
  const own = acts && { up: () => move(-1), down: () => move(1), off };
  return <views.ViewOnPage key={view} view={view} on={page} title={part.title} set={part.set} acts={own} />;
}

const AT_END = "It stands there already.";

/** What stands on top of a page of a kind, for each of its pages the same one. The page itself has its title above. */
export function ViewOnTop({ view, page }: { view: string; page: string }) {
  const { part: views, why } = useViews(true);
  // The page can be read without it.
  if (!views) return why === undefined ? <Waiting why={undefined} /> : null;
  return <views.ViewOnPage key={view} view={view} on={page} isAlone acts={{}} />;
}

/** The page "Views" has them below its text, as a folder has its pages. */
export function AllViews() {
  const { part: views, why } = useViews(true);
  if (!views) return why === undefined ? <Waiting why={undefined} /> : <p role="alert">The views did not come. Load the page again.</p>;
  return <views.ViewsHere />;
}

function PlacePart({ part, page, links, acts }: Own) {
  const place = leadsTo(part, page, links);
  const { one, isKnown, why } = usePlace(place === page ? null : place);
  const isGone = place === null || (place !== page && isKnown && one === undefined);
  const name = place === page || place === null ? undefined : (one?.page?.title ?? placeName(place, one?.written));
  const inside = isGone ? (
    <p className="soft">{GONE}</p>
  ) : place !== page && !isKnown ? (
    <Waiting why={why} />
  ) : (
    <Inside key={`${place} ${part.kind} ${part.view}`} part={part} place={place} />
  );
  // On a page of its own the title of the page says what it is.
  if (part.whole) return <section aria-label={part.title}>{inside}</section>;
  return (
    <section className="part" aria-label={part.title}>
      <Head part={part} page={page} place={place} name={name} isGone={isGone} acts={acts} />
      {inside}
    </section>
  );
}

function Head({ part, page, place, name, isGone, acts }: Omit<Own, "links"> & { place: string | null; name: string | undefined; isGone: boolean }) {
  const space = useSpace();
  const { go, link } = useGoing();
  const { say, tell } = useTelling();
  const { value } = useAnswer<Places>(isGone || place === null ? null : placesIn(place));
  const own = value?.places.find(({ page }) => page?.whole === part.show)?.key;
  const isBusy = useRef(false);
  const { sign } = SHOWS[part.show];
  const makeOwn = async () => {
    if (isBusy.current || place === null) return;
    isBusy.current = true;
    try {
      const { key, version } = await ownPage(space, part, place);
      const where = name ?? "this page";
      const undo = () => void space.act("/api/page/trash", { key, saw: version }, [placesIn(place)]).catch((error: unknown) => tell(whyOf(error)));
      say({ says: `It has its own page now, in ${where}. The part here stays.`, undo });
    } catch (error) {
      tell(whyOf(error));
    }
    isBusy.current = false;
  };
  const title = (
    <>
      <Sign name={sign} />
      <bdi>{part.title || SHOWS[part.show].name}</bdi>
    </>
  );
  const toOwn = own === undefined ? undefined : link(folderAddress(own));
  const from = place !== null && name !== undefined && place !== parents(page).at(-1) ? { name, ...link(folderAddress(place)) } : undefined;
  const mayMake = own === undefined && !isGone && acts !== undefined;
  return (
    <div className="part-head">
      <h3>
        {toOwn ? (
          <a href={toOwn.href} onClick={toOwn.onOpen}>
            {title}
          </a>
        ) : (
          title
        )}
      </h3>
      {from && (
        <span className="soft">
          from{" "}
          <a href={from.href} onClick={from.onOpen}>
            <bdi>{from.name}</bdi>
          </a>
        </span>
      )}
      <div className="part-acts">
        {own !== undefined && <SignButton sign="window" name="Open its page" onClick={() => go(folderAddress(own))} />}
        {mayMake && <SignButton sign="window" name="Make it a page of its own" onClick={() => void makeOwn()} />}
        {acts && <PartMenu part={part} page={page} place={place} name={name} own={own} acts={acts} onOwn={mayMake ? () => void makeOwn() : undefined} />}
      </div>
    </div>
  );
}

function PartMenu({ part, page, place, name, own, acts, onOwn }: { part: PartOf; page: string; place: string | null; name: string | undefined; own: string | undefined; acts: PartActs; onOwn: (() => void) | undefined }) {
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const [step, setStep] = useState("");
  const { value } = useAnswer<Places>(step === "belongs" ? placesIn("") : null);
  const called = namesIn(value?.places ?? []);
  const places = (value?.places ?? []).filter(({ key }) => key !== page && !isApart(key));
  const groups: MenuGroup[] =
    step === "belongs"
      ? [
          {
            name: "Show what belongs to",
            items: [{ id: "at #", name: "This page", sign: "doc", isChosen: place === page }, ...places.map(({ key, page }) => ({ id: `at /${key}`, name: called(key), look: lookOf(key, page), isChosen: key === place }))],
          },
        ]
      : [
          {
            items: [
              ...(own !== undefined ? [{ id: "open", name: "Open its page", sign: "window" as const }] : onOwn ? [{ id: "own", name: "Make it a page of its own", sign: "window" as const }] : []),
              { id: "belongs", name: `Shows ${place === page ? "this page" : (name ?? "nothing")}`, sign: "folder" as const, isStay: true },
            ],
          },
          {
            items: [
              { id: "up", name: "Move up", sign: "move" as const },
              { id: "down", name: "Move down", sign: "move" as const },
            ],
          },
          { items: [{ id: "off", name: "Take it off this page", sign: "close" as const }] },
        ];
  const choose = (id: string) => {
    if (id === "belongs") return setStep(id);
    if (id === "open" && own !== undefined) return go(folderAddress(own));
    if (id === "own") return onOwn?.();
    if (id === "up" || id === "down") return void (acts.move(id === "up" ? -1 : 1) || tell(AT_END));
    if (id.startsWith("at ")) return void acts.change({ to: id.slice(3) });
    const undo = acts.off();
    if (undo) say({ says: "Taken off this page. What is in it stays.", undo });
  };
  return <Menu trigger={<SignButton sign="more" name={`More for ${part.title || SHOWS[part.show].name}`} />} step={step} groups={groups} onChoose={choose} onOpen={(isOpen) => isOpen && setStep("")} />;
}

function Inside({ part, place }: { part: PartOf; place: string }): ReactNode {
  const [query, setQuery] = useState(() => wantsView(part));
  const { part: tasks, why } = useTasks(part.show === "tasks");
  if (part.show === "tasks") {
    if (tasks) return <tasks.TasksHere page={place} name={part.title} starts={part.view} />;
    return why === undefined ? <Waiting why={undefined} /> : <p role="alert">The tasks did not come. Load the page again.</p>;
  }
  if (part.show === "pages") return <PagesHere place={place} />;
  const turn = (address: string) => setQuery(queryIn(address));
  return <Below place={place} title={part.title} query={query} inText={{ turn, kind: part.kind }} />;
}

/** Begins a page in this place, in the window that every "New page" opens. */
function NewHere({ place }: { place: string }) {
  const open = useNewPage();
  if (!open) return null;
  return (
    <button type="button" className="part-new" aria-haspopup="dialog" onClick={({ altKey }) => open(place, { isAtOnce: altKey })}>
      <Sign name="plus" />
      New page
    </button>
  );
}

/** Begins a page of a kind, with the text and the sign of that kind. It stands beside the first places, and can be moved. */
export function NewOfKind({ kind, name }: { kind: `types/${string}`; name: string }) {
  const space = useSpace();
  const { go } = useGoing();
  const { tell } = useTelling();
  const isBusy = useRef(false);
  const begin = async () => {
    if (isBusy.current) return;
    isBusy.current = true;
    try {
      go(folderAddress((await beginPage(space, kind, "")).key));
    } catch (error) {
      tell(whyOf(error));
    }
    isBusy.current = false;
  };
  if (space.me.role === "read" || kind === "types/task") return null;
  return (
    <button type="button" className="part-add" aria-label={`New ${name}`} onClick={() => void begin()}>
      <Sign name="plus" />
      New
    </button>
  );
}

function PagesHere({ place }: { place: string }) {
  /** One answer has only so many, and the next one begins behind its last. */
  const [parts, setParts] = useState<readonly string[]>([""]);
  return (
    <>
      <ul className="part-list">
        {parts.map((after, at) => (
          <SomePages key={after} place={place} after={after} {...(at === parts.length - 1 && { onMore: (last: string) => setParts([...parts, last]) })} />
        ))}
      </ul>
      <NewHere place={place} />
    </>
  );
}

function SomePages({ place, after, onMore }: { place: string; after: string; onMore?: (last: string) => void }) {
  const { link } = useGoing();
  const { value, why } = useAnswer<Places>(placesIn(place, after));
  if (!value) return <li><Waiting why={why} /></li>;
  const called = namesIn(value.places);
  const last = value.places.at(-1)?.key;
  const isMore = onMore !== undefined && last !== undefined && value.places.length < value.total;
  const pages = value.places.filter(({ page }) => !page?.whole);
  return (
    <>
      {pages.map(({ key, page }) => {
        const { href, onOpen } = link(addressOf(key, page));
        return (
          <li key={key}>
            <a href={href} onClick={onOpen}>
              <Tile look={lookOf(key, page)} />
              <b>
                <bdi>{called(key)}</bdi>
              </b>
            </a>
          </li>
        );
      })}
      {!after && !pages.length && <li className="soft">No pages in here yet.</li>}
      {isMore && (
        <li>
          <Button kind="quiet" onClick={() => onMore(last)}>
            Show more pages
          </Button>
        </li>
      )}
    </>
  );
}
