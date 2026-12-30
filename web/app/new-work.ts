import { useRef } from "react";

import { beginWork, type Sent } from "../client/handed.ts";
import type { JobShown } from "../client/jobs.ts";
import type { ChangedTask } from "../client/shapes.ts";
import { UNTITLED } from "../design/title.tsx";
import { pageAddress, taskAddress } from "./journal/index.tsx";
import { firstKeys, willBegin, workBegun } from "./page/index.tsx";
import { AT_WORK, belowOf, placesIn, TODAY } from "./questions.ts";
import { useGoing, useSpace, useTelling } from "./using.tsx";
import { whyOf } from "./words.ts";

/** Begins work: makes its page and goes there, with the cursor in the title. Nobody hears of it before it is handed over.
 * Two quick presses make one. */
export function useNewWork(): (at?: { page?: string | null; who?: string }) => Promise<void> {
  const space = useSpace();
  const { tell } = useTelling();
  const { go } = useGoing();
  const isMaking = useRef(false);
  return async ({ page, who } = {}) => {
    if (isMaking.current) return;
    isMaking.current = true;
    // What the person types until the page is there is kept for it.
    firstKeys.keep();
    const below = page ?? "";
    const act = <Value,>({ path, body }: Sent) => space.act<Value>(path, body, [AT_WORK, TODAY, placesIn(below), ...(below ? [belowOf(below)] : [])]);
    try {
      const made = await act<JobShown>(beginWork(UNTITLED, below));
      // The page is there, whether this works or not.
      const given = who ? await act<ChangedTask>({ path: "/v1/do/task.change", body: { task: made.task, saw: made.version, for: who } }).catch((error: unknown) => void tell(whyOf(error))) : undefined;
      if (made.page) {
        willBegin(made.page.key);
        workBegun.set(made.page.key, { key: made.task, version: given?.line.version ?? made.version });
      }
      else firstKeys.drop();
      go(made.page ? pageAddress(made.page.key) : taskAddress(made.task));
    } catch (error) {
      firstKeys.drop();
      tell(whyOf(error));
    }
    isMaking.current = false;
  };
}
