import { useSyncExternalStore } from "react";

import type { Page, PageSaved } from "../../../client/shapes.ts";
import type { Space } from "../../../client/space.ts";
import { idOf, type Which } from "../../../client/which.ts";
import { Writing, type Stored, type Told } from "./writing.ts";

type Text = Pick<Page, "version" | "doc" | "links" | "links_unknown">;

/** Nobody can write in a page that cannot be read as parts. */
const storedAs = ({ version, doc, links, links_unknown }: Text): Stored => {
  if (!doc) throw new Error("this page cannot be read as parts");
  return { version, doc, ...(!links_unknown && { links }) };
};

/** The text of a page. If something of it was not saved when it was last here, that stands in it. `page` comes from
 * `space.asStored`, and has a `doc`. */
export function writingOf(space: Space, which: Which, page: Text): Writing {
  const id = idOf(which);
  const before = space.kept.get(id);
  if (before instanceof Writing && !before.isSaved) {
    before.heard(storedAs(page));
    return before;
  }
  const writing = new Writing(storedAs(page), {
    save: async (saw, left) => storedAs(await space.act<PageSaved>("/api/page/save", { key: which.key, ...(saw > 0 && { saw }), left }, [])),
    read: async () => storedAs(await space.asStored(which.key)),
  });
  space.kept.set(id, writing);
  return writing;
}

/** How far the text is saved, and what waits for the person. */
export const useTold = (writing: Writing): Told =>
  useSyncExternalStore(
    (tell) => writing.watch(tell),
    () => writing.told,
  );
