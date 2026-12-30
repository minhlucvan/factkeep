import { useMemo, type ReactNode } from "react";

import { CHANGE } from "../../client/jobs.ts";
import type { Page as PageShown } from "../../client/shapes.ts";
import { partsOf } from "../folder/index.tsx";
import { pageOf, taskOf, TODAY, touchedBy } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { isUnknown, whyOf } from "../words.ts";
import { CommentsHere, OneThread, useComments } from "./comments.tsx";
import { WorkQuestions } from "./work.tsx";
import "./page.css";

export { Questions } from "./plan.tsx";
export { UntrueOf } from "./untrue.tsx";

/** What a person did with a thread. */
export type Settled = { is: "said"; words: string } | { is: "closed" };
type Own = { page: string; thread: string; onSending: (isOn: boolean) => void; onDone: (what: Settled) => void; children: ReactNode };

/** One thread of a page, away from the page: all that was said, and the line to reply. `children` stand there until it came,
 * and also if it does not come. */
export function Talk(own: Own) {
  const { value: page, why } = useAnswer<PageShown>(pageOf(own.page));
  if (page) return <Known {...own} page={page} />;
  return <Without why={why}>{own.children}</Without>;
}

/** All that was said about a page, away from it, and the line to begin a thread. No words are marked, so all of it stands here. */
export function AllTalk({ page: key }: { page: string }) {
  const { value: page, why } = useAnswer<PageShown>(pageOf(key));
  return page ? <AllOf page={page} /> : <Without why={why}>{null}</Without>;
}
const NO_PARTS: [] = [];
const AllOf = ({ page }: { page: PageShown }) => <CommentsHere comments={useComments({ page, parts: NO_PARTS, blocks: undefined, isMarked: false })} />;

const Without = ({ why, children }: { why: unknown; children: ReactNode }) => (
  <>
    {children}
    {why !== undefined && !isUnknown(why) && <p role="alert">{whyOf(why)}</p>}
  </>
);

const PATHS = { said: "/v1/do/thread.reply", closed: "/v1/do/thread.resolve" };

function Known({ page, thread, onSending, onDone, children }: Omit<Own, "page"> & { page: PageShown }) {
  const parts = useMemo(() => (page.doc ? partsOf(page.doc, page.title) : []), [page.doc, page.title]);
  const comments = useComments({ page, parts, blocks: undefined });
  const one = [...comments.here, ...comments.atWords].find((it) => it.thread === thread);
  if (!one) return <Without why={comments.why}>{children}</Without>;
  const does: typeof comments.does = async (path, body, says, undo) => {
    const is = path === PATHS.said || path === CHANGE ? "said" : path === PATHS.closed ? "closed" : undefined;
    if (!is) return comments.does(path, body, says, undo);
    onSending(true);
    // Whoever goes through what waits says what was done, with the way back.
    const isDone = await comments.does(path, body);
    if (!isDone) onSending(false);
    else onDone(is === "said" ? { is, words: (body as { text: string }).text } : { is });
    return isDone;
  };
  return <OneThread one={one} comments={{ ...comments, does }} where="alone" />;
}

/** All that an agent asks about this page of work, with the same answers to press as on the page. `children` stand there until
 * it came. */
export function WorkAsks({ page: key, onSent, children }: { page: string; onSent: (words: string) => void; children: ReactNode }) {
  const { value: page } = useAnswer<PageShown>(pageOf(key));
  const work = page?.work;
  if (!page || !work) return children;
  return <WorkQuestions page={page} work={work} touched={[...touchedBy(key), taskOf(work.task.key), TODAY]} onSent={onSent} />;
}
