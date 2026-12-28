import type { PageStep, PageStepsRead, RunStory } from "../../client/shapes.ts";
import { keptSteps, runOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { nameOf, runWith } from "../words.ts";
import { above, hasYesAhead, madeBy, PageLink, useNames } from "../work/index.tsx";

/** A result of work that follows a page. `goes` is the page below which the next yes puts it, or `null` if it stays with the
 * work. Without it nobody can tell. */
export type OfWork = { by: string | undefined; work: { key: string; title: string }; goes: string | null | undefined };

export function resultOf(run: RunStory, steps: readonly PageStep[] | undefined, key: string): OfWork | undefined {
  const { work } = run;
  const one = madeBy(run).find(({ what }) => what.key === key);
  if (!one || !work) return undefined;
  const isAhead = run.stopped ? false : hasYesAhead(run.steps, steps, key);
  return { by: one.by, work: { key: work.page.key, title: work.title }, goes: one.place === undefined || isAhead === false ? null : isAhead ? above(one.place) : undefined };
}

/** The work that this page is a result of. Its own place is only a number, which says nothing to a person. */
export function useOfWork(key: string): OfWork | undefined {
  const which = key.startsWith("sys/drafts/") ? runWith(key) : undefined;
  const { value: run } = useAnswer<RunStory>(which === undefined ? null : runOf(which));
  const { value: kept } = useAnswer<{ value: { _steps?: PageStepsRead } }>(run ? keptSteps(run.playbook.key, run.playbook.version) : null);
  return run && resultOf(run, kept?.value._steps?.steps, key);
}

/** The line below the title of a result: who made it, for which work, and what a yes does with it. */
export function MadeFor({ result: { by, work, goes } }: { result: OfWork }) {
  // The names of pages are asked for by what lies in them.
  const nameOfPage = useNames([goes ? `${goes}/x` : undefined]);
  const isDraft = goes !== null;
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
          {goes === "" && " Goes to the top of the space after the yes."}
          {goes && (
            <>
              {" "}
              Goes to <bdi>{nameOfPage(goes)}</bdi> after the yes.
            </>
          )}
        </span>
      </p>
    </div>
  );
}
