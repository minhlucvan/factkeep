import { useRef, useState, type ReactElement } from "react";

import type { FollowableList, Places, RunList } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Note } from "../../design/note.tsx";
import type { View } from "../../views/view.ts";
import { Waiting } from "../frame/index.tsx";
import { FOLLOWABLE, folderAddress, placesIn, runsOf } from "../questions.ts";
import { followed, StartWork } from "../starting.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many } from "../words.ts";
import { addressOf, columnsIn, readView, withLayout } from "./asked.ts";
import { Asked, Bar } from "./bar.tsx";
import { Pages, Plain } from "./pages.tsx";
import type { InText } from "./folder.tsx";
import { listOf, othersIn, VIEWS } from "./work.ts";

/** With so much work one looks for a word instead of reading all of it. */
const MANY = 30;

/** The work that a page lists. The views are the same for everyone, and what a person changes about them stands in the
 * address. A card goes to no other column by hand, because work goes on by its steps. */
export function WorkBelow({ place, title, query, inText }: { place: string; title: string; query: URLSearchParams; inText?: InText }) {
  const going = useGoing();
  const go: typeof going.go = inText ? (to) => inText.turn(to) : going.go;
  const { me } = useSpace();
  const [words, setWords] = useState("");
  const { value, why } = useAnswer<RunList>(runsOf(place));
  const read = readView(query, VIEWS);
  if (!value) return <Waiting why={why} />;
  if ("problem" in read) return <Note action={<Button onClick={() => go(folderAddress(place), "instead")}>Show the first view</Button>}>{read.problem}</Note>;
  const { view, saved, isChanged } = read;
  const rows = listOf(value.runs, view, words);
  const { columns, all, total } = rows;
  const isLong = all > MANY;
  const more = <NewWork place={place} runs={value.runs} isBelow />;
  const turn = (next: View) => go(addressOf(place, VIEWS, saved, next), "instead");
  return (
    <section className="coll" aria-label={`Pages in ${title}`}>
      <Bar place={place} views={VIEWS} saved={saved} view={view} isChanged={isChanged} columns={columns} asked={new Set()} writes={false} onView={turn} onAsked={() => undefined} mayAdd={me.role !== "read"} onAdd={(layout) => turn(withLayout(view, layout, columns))} onRename={() => Promise.resolve(false)} onRemove={() => undefined} onTurn={inText?.turn}>
        <NewWork place={place} runs={value.runs} />
      </Bar>
      <Asked view={view} isChanged={isChanged} columns={columns} onView={turn} onBack={() => turn(saved)} />
      <div className={isLong || total !== all ? "lfind" : "unseen"}>
        {isLong && <input type="search" value={words} placeholder={`Search in ${title}`} aria-label={`Search in ${title}`} onChange={(event) => setWords(event.target.value)} />}
        <p className="soft" role="status">
          {total === all ? many(all, "page") : `${(total ?? 0).toLocaleString("en-GB")} of ${many(all, "page")}`}
        </p>
      </div>
      <Pages title={title} place={place} rows={rows} columns={columnsIn(columns, view, new Set())} more={() => undefined} isAsking={false} onPut={() => Promise.reject(new Error("The steps say how this work stands."))} onEdit={() => undefined} heading={(_, inside) => inside} onMonth={() => undefined} foot={() => more} />
      {total === 0 && view.layout !== "calendar" && <p className="soft folder-says">{words.trim() ? "Nothing found." : all ? "No page fits. Take a condition away." : "Nothing here yet."}</p>}
      {view.layout !== "board" && more}
      {(value.unreadable?.length ?? 0) > 0 && <p className="soft small folder-says">{`${many(value.unreadable?.length ?? 0, "page")} cannot be read.`}</p>}
      <Others place={place} title={title} runs={value.runs} />
    </section>
  );
}

/** The pages of this place that are no work. Without them nobody would find what lay here before the work came. */
function Others({ place, title, runs }: { place: string; title: string; runs: RunList["runs"] }) {
  /** One answer has only so many, and the next one begins behind its last. */
  const [parts, setParts] = useState<readonly string[]>([""]);
  return parts.map((after, at) => <OthersIn key={after} place={place} title={title} runs={runs} after={after} isFirst={at === 0} {...(at === parts.length - 1 && { onMore: (last: string) => setParts([...parts, last]) })} />);
}

function OthersIn({ place, title, runs, after, isFirst, onMore }: { place: string; title: string; runs: RunList["runs"]; after: string; isFirst: boolean; onMore?: (last: string) => void }): ReactElement | null {
  const { value, why } = useAnswer<Places>(placesIn(place, after));
  if (!value) return <Waiting why={why} />;
  const rows = othersIn(value.places, runs);
  const last = value.places.at(-1)?.key;
  const isMore = onMore !== undefined && last !== undefined && value.places.length < value.total;
  if (!rows.length && !isMore) return null;
  return (
    <section aria-label={`Other pages in ${title}`}>
      {isFirst && (
        <div className="lst">
          <h3>Other pages</h3>
        </div>
      )}
      <Plain title={`Other pages in ${title}`} rows={rows} />
      {isMore && (
        <Button kind="quiet" onClick={() => onMore(last)}>
          Show more pages
        </Button>
      )}
    </section>
  );
}

/** Starts more work of the kind that stands here, from the bar or below what is listed. */
function NewWork({ place, runs, isBelow = false }: { place: string; runs: RunList["runs"]; isBelow?: boolean }) {
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  const { value } = useAnswer<FollowableList>(FOLLOWABLE);
  const newest = runs.map(followed).find((page) => page !== undefined);
  const one = value?.pages.find(({ page }) => page.id !== undefined && page.id === newest);
  // Without steps that have a yes, no work can start.
  if (!one || me.role === "read") return null;
  return (
    <>
      <button ref={button} type="button" className={isBelow ? "more" : "new"} aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        {isBelow ? "+ New" : "New"}
      </button>
      <StartWork page={one.page.key} title={one.title} list={place} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} />
    </>
  );
}
