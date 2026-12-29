import { useEffect, useRef, useState } from "react";

import type { Page as PageShown } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { coming } from "../on-need.ts";
import type { Writing } from "./editor/index.tsx";

export type Editor = typeof import("./editor/index.tsx");
/** The editor is as large as all else together, so it comes only for whoever may write. */
export const useEditor = coming<Editor>(() => import("./editor/index.tsx"));

/** A place where no page is yet, as if it were an empty one. */
export const noPage = (key: string, title: string): PageShown => ({
  key,
  version: 0,
  newest: 0,
  title,
  by: {},
  at: "",
  trashed: false,
  writes: true,
  look: {},
  frame: {},
  properties: { list: [], beside: [] },
  doc: { type: "doc", content: [] },
  links: {},
  from_file: null,
  history: [],
  only_words_of_folder: false,
});

/** The text that this person writes in. It gets what others write, and comes from the server letter by letter. */
export function useWriting(space: Space, page: PageShown, writes: boolean, editor: Editor | undefined): { writing: Writing | undefined; left: Writing | undefined; why: unknown } {
  const { key, version } = page;
  const [now, setNow] = useState<{ writing?: Writing; why?: unknown }>({});
  const { writing } = now;
  /** The values of other pages in the text, as it was last asked for. */
  const says = JSON.stringify(page.values ?? []);
  const asked = useRef<string>(undefined);
  useEffect(() => {
    if (!writes || !editor || (writing && (writing.version > version || (writing.version === version && asked.current === says)))) return;
    let isOver = false;
    const stored = version === 0 ? Promise.resolve(page) : space.asStored(key);
    stored.then(
      (page) => {
        if (isOver || !page.doc) return;
        asked.current = says;
        if (writing) writing.heard(editor.storedAs(page));
        else setNow({ writing: editor.writingOf(space, { key }, page) });
      },
      (why: unknown) => {
        // A text that is on the screen stays, and the next change asks again.
        if (!isOver && !writing) setNow({ why });
      },
    );
    return () => {
      isOver = true;
    };
    // Only another version, or a value that moved, is a reason to ask.
  }, [space, key, version, says, writes, writing, editor]);
  // Whoever leaves the page does not leave words behind that wait for their turn.
  useEffect(() => () => writing?.now(), [writing]);
  return { writing: writes ? writing : undefined, left: writes ? undefined : writing, why: now.why };
}
