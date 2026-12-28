import { useRef, useState } from "react";

import type { FollowableList, RunList } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Note } from "../../design/note.tsx";
import type { View } from "../../views/view.ts";
import { Waiting } from "../frame/index.tsx";
import { FOLLOWABLE, folderAddress, runsOf } from "../questions.ts";
import { followed, StartWork } from "../starting.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many } from "../words.ts";
import { addressOf, columnsIn, readView } from "./asked.ts";
import { Asked, Bar } from "./bar.tsx";
import { Pages } from "./pages.tsx";
import { listOf, VIEWS } from "./work.ts";

/** With so much work one looks for a word instead of reading all of it. */
const MANY = 30;

/** The work that a page lists. The views are the same for everyone, and what a person changes about them stands in the
 * address. A card goes to no other column by hand, because work goes on by its steps. */
export function WorkBelow({ place, title, query }: { place: string; title: string; query: URLSearchParams }) {
  const { go } = useGoing();
  const [words, setWords] = useState("");
  const { value, why } = useAnswer<RunList>(runsOf(place));
  const read = readView(query, VIEWS);
  if (!value) return <Waiting why={why} />;
  if ("problem" in read) return <Note action={<Button onClick={() => go(folderAddress(place), "instead")}>Show the first view</Button>}>{read.problem}</Note>;
  const { view, saved, isChanged } = read;
  const rows = listOf(value.runs, view, words);
  const { columns, all, total } = rows;
  const isLong = all > MANY;
  const turn = (next: View) => go(addressOf(place, VIEWS, saved, next), "instead");
  return (
    <section className="coll" aria-label={`Pages in ${title}`}>
      <Bar place={place} views={VIEWS} saved={saved} view={view} isChanged={isChanged} columns={columns} asked={new Set()} writes={false} onView={turn} onAsked={() => undefined} onAdd={() => undefined} onRename={() => Promise.resolve(false)} onRemove={() => undefined}>
        <NewWork place={place} runs={value.runs} />
      </Bar>
      <Asked view={view} isChanged={isChanged} columns={columns} onView={turn} onBack={() => turn(saved)} />
      <div className={isLong || total !== all ? "lfind" : "unseen"}>
        {isLong && <input type="search" value={words} placeholder={`Search in ${title}`} aria-label={`Search in ${title}`} onChange={(event) => setWords(event.target.value)} />}
        <p className="soft" role="status">
          {total === all ? many(all, "page") : `${(total ?? 0).toLocaleString("en-GB")} of ${many(all, "page")}`}
        </p>
      </div>
      <Pages title={title} place={place} rows={rows} columns={columnsIn(columns, view, new Set())} more={() => undefined} isAsking={false} onPut={() => Promise.reject(new Error("The steps say how this work stands."))} onEdit={() => undefined} heading={(_, inside) => inside} onMonth={() => undefined} />
      {total === 0 && view.layout !== "calendar" && <p className="soft folder-says">{words.trim() ? "Nothing found." : all ? "No page fits. Take a condition away." : "Nothing here yet."}</p>}
      {(value.unreadable?.length ?? 0) > 0 && <p className="soft small folder-says">{`${many(value.unreadable?.length ?? 0, "page")} cannot be read.`}</p>}
    </section>
  );
}

/** Starts more work of the kind that stands here. */
function NewWork({ place, runs }: { place: string; runs: RunList["runs"] }) {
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
      <button ref={button} type="button" className="new" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        New
      </button>
      <StartWork page={one.page.key} title={one.title} list={place} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} />
    </>
  );
}
