import type { Page, PageStep, PageStepsRead, Reviewed, RunStory } from "../../client/shapes.ts";
import { keptSteps, runOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { nameOf, runWith } from "../words.ts";
import { When } from "./parts.tsx";
import { standsNow } from "./says.ts";
import { above, hasYesAhead, madeBy, PageLink, useNames } from "../work/index.tsx";

/** A result of work that follows a page. `asks` is the version for whose yes its step waits, as that of an agent on trial
 * does: the work stands still until then, and the yes puts it nowhere. `goes` is the page below which the next yes puts it, or `null` if it stays with the
 * work. Without it nobody can tell. */
export type OfWork = { by: string | undefined; work: { key: string; title: string }; goes: string | null | undefined; asks?: number };

export function resultOf(run: RunStory, steps: readonly PageStep[] | undefined, key: string): OfWork | undefined {
  const { work } = run;
  const one = madeBy(run).find(({ what }) => what.key === key);
  if (!one || !work) return undefined;
  const asks = run.stopped ? undefined : run.steps.find(({ stage, decide }) => stage === "undecided" && decide?.some((page) => page.key === key))?.decide?.find((page) => page.key === key);
  const isAhead = run.stopped ? false : hasYesAhead(run.steps, steps, key);
  return { by: one.by, work: { key: work.page.key, title: work.title }, goes: one.place === undefined || isAhead === false ? null : isAhead ? above(one.place) : undefined, ...(asks && { asks: asks.version }) };
}

/** The run that this place in the trail of a page names. A page that went to its place after a yes keeps the draft that it was. */
const draftIn = (evidence: Reviewed["evidence"] | undefined): string | undefined => evidence?.find(({ source }) => source.startsWith("sys/drafts/") && runWith(source.split("@")[0]!) !== undefined)?.source.split("@")[0];

/** The work that this page is a result of. Its own place is only a number, which says nothing to a person. */
export function useOfWork(key: string): OfWork | undefined {
  const which = key.startsWith("sys/drafts/") ? runWith(key) : undefined;
  const { value: run } = useAnswer<RunStory>(which === undefined ? null : runOf(which));
  const { value: kept } = useAnswer<{ value: { _steps?: PageStepsRead } }>(run ? keptSteps(run.playbook.key, run.playbook.version) : null);
  return run && resultOf(run, kept?.value._steps?.steps, key);
}

/** The work that made a page at its place. Whoever writes a page can name any draft, so only what the work says counts. */
export const placedBy = (run: RunStory | undefined, key: string): Pick<OfWork, "by" | "work"> | undefined => {
  const one = run && madeBy(run).find(({ what, is_draft: isDraft }) => what.key === key && !isDraft);
  return one && run.work && { by: one.by, work: { key: run.work.page.key, title: run.work.title } };
};

/** The one line below the title: which work made the page, and who said yes to it as it stands. */
export function Strip({ page, of, review }: { page: Page; of: OfWork | undefined; review: Reviewed | undefined }) {
  const draft = of ? undefined : draftIn(review?.evidence);
  const { value: run } = useAnswer<RunStory>(draft === undefined ? null : runOf(runWith(draft)!));
  if (of) return <MadeFor result={of} letOn={review?.version === page.version && review.decision?.act === "let_on" ? (review.decision.by ?? null) : undefined} />;
  const made = placedBy(run, page.key);
  const { approved } = page;
  if (!made && !isApproved(page)) return null;
  // The file that a page is stands in that line already.
  return (
    <div id={page.from_file ? undefined : "strip"}>
      <p className={page.from_file ? "soft small approved" : "soft path"}>
        <span>
          {made && (
            <>
              Made{made.by && <> by <bdi>{nameOf(made.by)}</bdi></>} in <PageLink page={made.work.key}>{made.work.title}</PageLink>.{" "}
            </>
          )}
          {isApproved(page) && (
            <>
              {approved?.by ? <bdi>{nameOf(approved.by)}</bdi> : "A person"} said yes{made ? "." : <>, <When at={approved!.at} />.</>}
            </>
          )}
        </span>
      </p>
    </div>
  );
}

/** Whether a person approved the page exactly as it stands there. */
const isApproved = (page: Page): boolean => standsNow(page, undefined) === "approved";

/** The line below the title of a result: who made it, for which work, and what a yes does with it. `letOn` is who let the
 * work go on with it before the signature. Nobody approved it by that, so the word does not stand here. */
export function MadeFor({ result: { by, work, goes, asks }, letOn }: { result: OfWork; letOn?: string | null | undefined }) {
  // The names of pages are asked for by what lies in them.
  const nameOfPage = useNames([goes ? `${goes}/x` : undefined]);
  const isDraft = goes !== null;
  // The yes that the step waits for lets the work go on, and moves nothing.
  const after = asks === undefined ? "after the yes" : "when the work is signed";
  return (
    <div id="strip">
      <p className="soft path">
        <span>
          {isDraft ? "Draft" : "Made"}
          {by && (
            <>
              {isDraft ? " from " : " by "}
              <bdi>{nameOf(by)}</bdi>,
            </>
          )}{" "}
          for <PageLink page={work.key}>{work.title}</PageLink>.
          {goes === null && " Stays with this work."}
          {goes === "" && ` Goes to the top of the space ${after}.`}
          {goes && (
            <>
              {" "}
              Goes to <bdi>{nameOfPage(goes)}</bdi> {after}.
            </>
          )}
          {letOn !== undefined && (
            <>
              {" "}
              <bdi>{letOn === null ? "A person" : nameOf(letOn)}</bdi> let the work go on with this, and it is not signed yet.
            </>
          )}
        </span>
      </p>
    </div>
  );
}
