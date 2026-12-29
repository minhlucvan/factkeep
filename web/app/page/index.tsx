import type { Rows } from "../folder/index.tsx";
import { usePlace } from "../place.ts";
import { belowOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { coming } from "./coming.ts";

export { coming };
export { beginPage, copyPage, KINDS, makePage, type KindOfPage } from "./making.ts";

/** What draws a page. It is not in the first part of the app, and the editor is a third one: without that a page can
 * still be read. */
const usePart = coming(() => import("./one.tsx"));

export function OnePage(own: { place: string; query: URLSearchParams }) {
  const { part, why } = usePart(true);
  // Asked for beside the part, so that the answers do not wait for it.
  usePlace(own.place);
  useAnswer<Rows>(belowOf(own.place));
  if (part) return <part.OnePage {...own} />;
  if (why !== undefined) return <p role="alert">This part of the app did not come. Load the page again.</p>;
  return <p className="soft opening">Opening…</p>;
}
