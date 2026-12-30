import { useEffect, useState, type ReactNode } from "react";

import type { Called, Page, Reviewed, TaskStory, WaitingOne } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Below, Closed, isAllThere, staysAsItIs, useBelow } from "../below.tsx";
import { Compared } from "../comparing/index.tsx";
import { Waiting } from "../frame/index.tsx";
import { useBesideYes } from "../page/index.tsx";
import { calledOf, pageOf, reviewOf, taskOf } from "../questions.ts";
import { Files, filesOf, MadeFile, MadePage, OPEN, Value, withoutTitle } from "../thing/index.tsx";
import { useAnswer } from "../using.tsx";
import { sentence } from "../words.ts";
import { besideWork, hidesMore, withoutSaid } from "./going.ts";

export type Moved = NonNullable<Page["moved"]>;

/** What a yes to this covers and the short changes do not say: all of a new page, what only its source has, what speaks
 * against it and what it was made from. `onRead` hears whether a yes may be said, and that comes only when all stands here.
 * If something moved below the page, it hears too what that is: the yes then also says that the page is still right with
 * exactly that.
 * With `children`, those say what changes. */
export function Whole({ one, onRead, onHidden, children }: { one: WaitingOne; /** Hears of each file of which nothing can be shown. */ onHidden?: ((path: string) => void) | undefined; onRead: (may: boolean, moved?: Moved) => void; children?: ReactNode }) {
  const { key, version, before, trashed } = one;
  const { value: review, why } = useAnswer<Reviewed>(reviewOf(key, version, before));
  const { value: story } = useAnswer<TaskStory>(one.task ? taskOf(one.task) : null);
  const { part, why: whyNoPart } = useBesideYes(true);
  const { value: called } = useAnswer<Called>(part && review ? calledOf(part.sourcesOf(review)) : null);
  const [read, setRead] = useState<ReadonlySet<string>>(new Set());
  const seen = (path: string) => setRead((now) => new Set([...now, path]));
  const isMade = review !== undefined && Boolean(review.file ?? review.frame) && !trashed;
  const files = review?.kind === "folder" && !trashed ? filesOf(review) : undefined;
  const isRead = isMade ? read.has("") : !files || files.all.slice(0, OPEN).every(({ path }) => read.has(path));
  const isOld = review !== undefined && review.moved.length > 0;
  const isLike = review !== undefined && !trashed && part?.isLikeFolder(review.text) === true;
  const { value: here, why: whyNoPage } = useAnswer<Page>((isOld || isLike) && !review.unreadable ? pageOf(key) : null);
  const page = isOld ? here : undefined;
  /** Whether it is still open if the words beside it are only those of the program of a folder. */
  const isAsking = isLike && !here && !whyNoPage;
  // The page can have gone on while this stood here. Its version says so.
  const old = isOld && page?.version === version && staysAsItIs(page) ? page : undefined;
  const below = old?.below ?? [];
  const compared = useBelow(below);
  const now = JSON.stringify(old?.moved);
  /** What this person was shown of it. If it changes under their eyes, they say themself that they read it again. */
  const [first, setFirst] = useState<string>();
  if (old && first === undefined) setFirst(now);
  const isSame = first === now;
  const isAll = review !== undefined && part !== undefined && review.unreadable === undefined && isRead && !isAsking;
  const may = isAll && !review.unchecked && (!isOld || (old !== undefined && isSame && isAllThere(below, compared)));
  useEffect(() => {
    onRead(may, old?.moved);
    // `onRead` is a new one with each drawing.
  }, [may, now]);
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
  const covers = coversOf({ ...besideWork(review, story?.line.own_page), evidence }, undefined, {}, called?.names, isAsking || (isLike && here?.version === version && part.isOnlyFolder(review.text, here.from_file)));
  const isNew = before === undefined;
  const told = withoutSaid(withoutTitle(review));
  const at = { name: key, version };
  return (
    <>
      <Marked review={review} />
      <Warnings review={old ? { ...review, moved: [] } : review} />
      {children}
      {review.unreadable !== undefined && <p role="alert">{sentence(review.unreadable)}</p>}
      {!trashed && isMade && <div className="review-whole">{review.file ? <MadeFile at={at} file={review.file} since={before} title={one.title} who={review.by} onRead={() => seen("")} onHidden={() => onHidden?.("")} /> : <MadePage at={at} kind="page" onRead={() => seen("")} />}</div>}
      {files && <div className="review-whole thing"><Files review={review} since={before ?? null} all={files} onRead={seen} onHidden={onHidden} /></div>}
      {!trashed && !isMade && !files && (isNew || hidesMore(one, told)) && (
        <section className="review-whole" aria-label={isNew ? "The whole text" : "All that changed"}>
          {isNew && <Value review={review} />}
          <Compared told={told} isWhole={isNew} />
        </section>
      )}
      {covers.length > 0 && <CoversBox all={covers} />}
      {old && (
        <div className="review-whole">
          <p>What it rests on has changed since it was written:</p>
          <Below all={below} told={compared} called={called?.names} />
          <p className="soft small">Your yes also says that this page is still right with that.</p>
        </div>
      )}
      {old && !isSame && (
        <p className="review-newer" role="alert">
          This changed while you had it open. Read what is new before you say yes.
          <Button onClick={() => setFirst(now)}>I read it</Button>
        </p>
      )}
      {page && <Closed page={page} />}
      {isAll && !may && !old && !page?.closed && (!isOld || page || whyNoPage) && <p className="soft small">{review.unchecked ? "You can say yes when everything below it can be read." : "You can say yes when what it rests on is up to date."}</p>}
    </>
  );
}
