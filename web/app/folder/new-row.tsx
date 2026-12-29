import { useRef, useState } from "react";

import type { KindList, KindShown } from "../../client/shapes.ts";
import { withBeside } from "../beside.ts";
import { beginPage, type KindOfPage } from "../page/index.tsx";
import { belowOf, folderAddress, KINDS } from "../questions.ts";
import { useAnswer, useGoing, useOpening, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { opener } from "./beside.ts";

/** The kind of the pages in this place. Where the place gives none, a new page is empty. */
export const kindIn = (kinds: readonly KindShown[], place: string): KindOfPage => (kinds.find(({ places }) => places.includes(place))?.key as KindOfPage | undefined) ?? "page";

/** Makes a page in this place that is like the others, and opens it beside them with the keyboard in its title. A page that
 * already stands beside a list gives its room to the new one. */
export function NewRow({ place, isIn = false, isBelow = false }: { place: string; isIn?: boolean; isBelow?: boolean }) {
  const space = useSpace();
  const { place: at, go } = useGoing();
  const { beside } = useOpening();
  const { tell } = useTelling();
  const { value, why } = useAnswer<KindList>(KINDS);
  const button = useRef<HTMLButtonElement>(null);
  const [isBusy, setBusy] = useState(false);
  const kind = kindIn(value?.kinds ?? [], place);
  // A task is no page that one begins.
  if (kind === "types/task") return null;
  const begin = async () => {
    if (isBusy) return;
    setBusy(true);
    try {
      const made = await beginPage(space, kind, place);
      space.answers.again(belowOf(place));
      if (made.why !== undefined) tell(whyOf(made.why));
      opener.now = button.current ?? undefined;
      if (beside && withBeside(at, made.key) !== undefined) beside(made.key);
      else go(folderAddress(made.key));
    } catch (error) {
      tell(whyOf(error));
    }
    setBusy(false);
  };
  // Until the kinds are known, nobody can say what a new page here begins with.
  const isEarly = !value && why === undefined;
  return (
    <button ref={button} type="button" className={isBelow ? "more" : isIn ? "part-add" : "new"} disabled={isEarly} onClick={() => void begin()}>
      {isBelow ? "+ New" : "New"}
    </button>
  );
}
