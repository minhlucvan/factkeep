import type { Followable, FollowableList, PageSteps } from "../../client/shapes.ts";
import { FOLLOWABLE, stepsOf } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { whyOf } from "../words.ts";
import { PageLink, WorkMap } from "./map.tsx";
import { Start } from "./start.tsx";

/** The pages of a space that work follows, each with its map. */
export function HowTheWorkRuns() {
  const { value, why } = useAnswer<FollowableList>(FOLLOWABLE);
  if (!value) return why === undefined ? null : <p role="alert">{whyOf(why)}</p>;
  return (
    <section aria-labelledby="ways">
      <h2 id="ways" className="pages-here">
        How the work runs
      </h2>
      <div className="panel">
        {value.pages.map((one) => (
          <OneWay key={one.page.key} one={one} />
        ))}
        {!value.pages.length && <p className="soft">No way of working yet. Write how you do it on a page, and choose “Make steps out of it” in its menu.</p>}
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
