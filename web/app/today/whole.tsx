import { useEffect, useState, type ReactNode } from "react";

import type { Called, Reviewed, WaitingOne } from "../../client/shapes.ts";
import { Compared } from "../comparing/index.tsx";
import { Waiting } from "../frame/index.tsx";
import { useBesideYes } from "../page/index.tsx";
import { calledOf, reviewOf } from "../questions.ts";
import { Files, filesOf, MadeFile, MadePage, OPEN, Value, withoutTitle } from "../thing/index.tsx";
import { useAnswer } from "../using.tsx";
import { sentence } from "../words.ts";
import { hidesMore, withoutSaid } from "./going.ts";

/** What a yes to this covers and the short changes do not say: all of a new page, what only its source has, what speaks
 * against it and what it was made from. `onRead` hears whether a yes may be said, and that comes only when all stands here.
 * With `children`, those say what changes. */
export function Whole({ one, onRead, children }: { one: WaitingOne; onRead: (may: boolean) => void; children?: ReactNode }) {
  const { key, version, before, trashed } = one;
  const { value: review, why } = useAnswer<Reviewed>(reviewOf(key, version, before));
  const { part, why: whyNoPart } = useBesideYes(true);
  const { value: called } = useAnswer<Called>(part && review ? calledOf(part.sourcesOf(review)) : null);
  const [read, setRead] = useState<ReadonlySet<string>>(new Set());
  const seen = (path: string) => setRead((now) => new Set([...now, path]));
  const isMade = review !== undefined && Boolean(review.file ?? review.frame) && !trashed;
  const files = review?.kind === "folder" && !trashed ? filesOf(review) : undefined;
  const isRead = isMade ? read.has("") : !files || files.all.slice(0, OPEN).every(({ path }) => read.has(path));
  const isAll = review !== undefined && part !== undefined && review.unreadable === undefined && isRead;
  const may = isAll && !review.unchecked && review.moved.length === 0;
  useEffect(() => {
    onRead(may);
    // `onRead` is a new one with each drawing.
  }, [may]);
  if (!review || !part) {
    return (
      <>
        {children}
        <Waiting why={why ?? (whyNoPart && "This part of the app did not come. Load the page again.")} />
      </>
    );
  }
  const { CoversBox, coversOf, Marked, Warnings } = part;
  // That it came out of its own task is no news.
  const evidence = review.evidence.filter(({ source, quote }) => source !== one.task || quote);
  const covers = coversOf({ ...review, evidence }, undefined, {}, called?.names);
  const isNew = before === undefined;
  const told = withoutSaid(withoutTitle(review));
  const at = { name: key, version };
  return (
    <>
      <Marked review={review} />
      <Warnings review={review} />
      {children}
      {review.unreadable !== undefined && <p role="alert">{sentence(review.unreadable)}</p>}
      {!trashed && isMade && <div className="review-whole">{review.file ? <MadeFile at={at} file={review.file} title={one.title} onRead={() => seen("")} /> : <MadePage at={at} onRead={() => seen("")} />}</div>}
      {files && <div className="review-whole thing"><Files review={review} since={before ?? null} all={files} onRead={seen} /></div>}
      {!trashed && !isMade && !files && (isNew || hidesMore(one, told)) && (
        <section className="review-whole" aria-label={isNew ? "The whole text" : "All that changed"}>
          {isNew && <Value review={review} />}
          <Compared told={told} isWhole={isNew} />
        </section>
      )}
      {covers.length > 0 && <CoversBox all={covers} />}
      {isAll && !may && <p className="soft small">{review.unchecked ? "You can say yes when everything below it can be read." : "You can say yes when it is up to date with what it rests on."}</p>}
    </>
  );
}
