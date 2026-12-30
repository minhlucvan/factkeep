import { useEffect, useRef } from "react";

import type { Page, PageAt } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { UNTITLED } from "../../design/title.tsx";
import { hasWords, partsOf } from "../folder/index.tsx";
import { AT_WORK, belowOf, folderAddress, placesIn, TODAY } from "../questions.ts";
import { useSpace } from "../using.tsx";
import { parents } from "../words.ts";
import type { Writing } from "./editor/index.tsx";
import { workBegun } from "./making.ts";

/** Whether nobody has written a title or a text yet. */
export const isBlank = ({ title, doc }: Pick<Page, "title" | "doc">): boolean => doc !== undefined && ["", UNTITLED].includes(title.trim()) && !hasWords(partsOf(doc, title));

/** The page of new work is made before its first letter. `begun` is its task as it was then. This is what goes if the person
 * who began it leaves it as it was: whatever was typed, saved or chosen on it keeps it. */
export function leftOver(begun: PageAt | undefined, page: Page, isSaved: boolean): { task: PageAt; page: PageAt } | undefined {
  const { key, version, trashed, work } = page;
  if (!begun || trashed || !isSaved || !work?.writing || work.task.version !== begun.version || !isBlank(page)) return undefined;
  return { task: begun, page: { key, version } };
}

async function takeAway(space: Pick<Space, "act">, { task, page }: NonNullable<ReturnType<typeof leftOver>>): Promise<void> {
  const above = parents(page.key).at(-1) ?? "";
  const touched = [AT_WORK, TODAY, placesIn(above), ...(above ? [belowOf(above)] : [])];
  // Each names the version that was seen. If somebody else wrote there meanwhile, the server refuses, and it all stays.
  await space.act("/v1/do/page.trash", { key: page.key, saw: page.version }, touched);
  await space.act("/v1/do/task.move", { task: task.key, saw: task.version, to: "dropped" }, touched);
}

/** Takes the page of new work away when its person goes on to another one without a word. */
export function useLeftEmpty(page: Page, writing: Writing | undefined): void {
  const space = useSpace();
  const last = useRef({ page, writing });
  useEffect(() => {
    last.current = { page, writing };
  });
  useEffect(
    () => () => {
      // Its frame can be drawn anew without anybody leaving.
      setTimeout(() => {
        const { page, writing } = last.current;
        if (decodeURIComponent(location.pathname).endsWith(folderAddress(page.key))) return;
        const gone = leftOver(workBegun.get(page.key), page, !writing || (writing.isSaved && writing.version === page.version));
        workBegun.delete(page.key);
        // Nobody asked for this, so nobody has to hear that it did not work.
        if (gone) void takeAway(space, gone).catch(() => undefined);
      });
    },
    [],
  );
}
