import type { Followable, FollowableList, PageSteps } from "../../client/shapes.ts";
import { FOLLOWABLE, stepsOf } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { whyOf } from "../words.ts";
import { PageLink, WorkMap } from "./map.tsx";
import { Start } from "./start.tsx";

/** The pages of a space that work follows, each with its map. As in the design, a space without any says nothing of it.
 * `within` is a place, and then only what lies in it is shown. */
export function HowTheWorkRuns({ within }: { within?: string }) {
  const { value, why } = useAnswer<FollowableList>(FOLLOWABLE);
  const pages = value?.pages.filter(({ page }) => within === undefined || page.key.startsWith(`${within}/`));
  if (pages && !pages.length) return null;
  if (!pages) return why === undefined ? null : <p role="alert">{whyOf(why)}</p>;
  return (
    <section aria-labelledby="ways">
      <h2 id="ways" className="ways-here">
        How the work runs
      </h2>
      <div className="panel">
        {pages.map((one) => (
          <OneWay key={one.page.key} one={one} />
        ))}
      </div>
    </section>
  );
}

function OneWay({ one: { page, title } }: { one: Followable }) {
  const { me } = useSpace();
  const { value } = useAnswer<PageSteps>(stepsOf(page.key));
  return (
    <div className="wy">
      <div className="wh">
        <PageLink page={page.key}>{title}</PageLink>
        {me.role !== "read" && <Start page={page.key} title={title} isNamed />}
      </div>
      {value && <WorkMap page={page.key} title={title} said={value} />}
    </div>
  );
}
