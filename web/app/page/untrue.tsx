import type { WorkPage } from "../../client/handed.ts";
import type { Page, TaskStory } from "../../client/shapes.ts";
import { taskOfDraft, untrue } from "../handed.ts";
import { pageOf, taskOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";

/** The boxes that are not as they should be, the worst first. */
export function Untrue({ work }: { work: WorkPage }) {
  return untrue(work).map(({ box, says }) => (
    <p key={box}>
      <b>
        <bdi>{box}</bdi>
      </b>{" "}
      <span className="soft">{says}</span>
    </p>
  ));
}

/** The page of the work from which this draft came. Whoever may not read that one hears nothing of it. */
function useWorkOf(draft: string): WorkPage | undefined {
  const task = taskOfDraft(draft);
  const { value: story } = useAnswer<TaskStory>(task === undefined ? null : taskOf(task));
  const own = story?.line.own_page;
  const { value: page } = useAnswer<Page>(own ? pageOf(own) : null);
  return page?.work ?? undefined;
}

/** The same beside the yes to what came out of the work, because one box can be why somebody says no. */
export function UntrueOf({ draft }: { draft: string }) {
  const work = useWorkOf(draft);
  if (!work || !untrue(work).length) return null;
  return (
    <section className="asks" role="note" aria-label="What is not as it should be">
      <Untrue work={work} />
    </section>
  );
}
