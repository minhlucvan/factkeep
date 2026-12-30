import { useSyncExternalStore } from "react";

import type { Page, PageSaved } from "../../../client/shapes.ts";
import type { Space } from "../../../client/space.ts";
import { idOf, type Which } from "../../../client/which.ts";
import { Refusal } from "../../../client/wire.ts";
import { begunAt, makeWork, tellMade } from "../begun.ts";
import { Writing, type Stored, type Told } from "./writing.ts";

type Text = Pick<Page, "version" | "title" | "doc" | "links" | "links_unknown">;

/** Nobody can write in a page that cannot be read as parts. */
export const storedAs = ({ version, title, doc, links, links_unknown }: Text): Stored => {
  if (!doc) throw new Error("this page cannot be read as parts");
  return { version, title, doc, ...(!links_unknown && { links }) };
};

/** The text of a page. If something of it was not saved when it was last here, that stands in it. `page` comes from
 * `space.asStored`, and has a `doc`. */
export function writingOf(space: Space, which: Which, page: Text): Writing {
  const begun = begunAt(which.key);
  const id = begun?.key ?? idOf(which);
  const before = space.keptAt(id);
  if (before instanceof Writing && !before.isSaved) {
    before.heard(storedAs(page));
    return before;
  }
  const writing = new Writing(storedAs(page), {
    save: async (saw, left, title) => {
      // The first save makes the page, and without a title its address would be one.
      const called = saw > 0 ? title : (title ?? page.title);
      if (!begun) return storedAs(await space.act<PageSaved>("/api/page/save", { key: which.key, ...(saw > 0 && { saw }), ...(called !== undefined && { title: called }), left }, []));
      const { page: made } = await makeWork(space, begun);
      try {
        return storedAs(await space.act<PageSaved>("/api/page/save", { key: made.key, saw: saw || made.version, ...(called !== undefined && { title: called }), left }, []));
      } finally {
        tellMade(begun);
      }
    },
    read: async () => {
      if (begun && !begun.made) throw new Refusal(404, { code: "missing", message: "this work is not made yet" });
      return storedAs(await space.asStored(begun?.made?.page.key ?? which.key));
    },
  });
  space.keep(id, writing);
  return writing;
}

/** How far the text is saved, and what waits for the person. */
export const useTold = (writing: Writing): Told =>
  useSyncExternalStore(
    (tell) => writing.watch(tell),
    () => writing.told,
  );
