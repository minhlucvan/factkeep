import type { Rows } from "../folder/index.tsx";
import { usePlace } from "../place.ts";
import { belowOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { coming } from "../on-need.ts";

export { coming };
export { firstKeys } from "./first-keys.ts";
export { beginPage, copyPage, KINDS, makePage, type KindOfPage, type Template, willBegin } from "./making.ts";
export { actOn, beginHere, begunIn, letterKey } from "./begun.ts";

/** What stands beside a yes, for the page of anything that is no page of text. Whoever took it from here at once would bring
 * it into the first part of the app. */
export const useBesideYes = coming(() => import("./beside-yes.ts"));
/** One thread of a page, for whoever goes through what waits. */
export const useTalk = coming(() => import("./talk.tsx"));
export { threadsOf } from "../threads.ts";
export type BesideYes = NonNullable<ReturnType<typeof useBesideYes>["part"]>;

/** One file of a folder in the editor, such as the handbook of an agent. */
export const useFileText = coming(() => import("./file-text.tsx"));
/** The property rows of a canvas page, loaded with the page part when a canvas shows them. */
export const useCanvasProperties = coming(() => import("./canvas-properties.tsx"));

/** What draws a page. It is not in the first part of the app, and the editor is a third one: without that a page can
 * still be read. */
const load = () => import("./one.tsx");
const usePart = coming(load);
/** Fetches it before anybody asks, so that nobody waits for it later. If it does not come now, the page asks again. */
export const fetchPage = (): void => void load().catch(() => undefined);

export function OnePage(own: { place: string; query: URLSearchParams }) {
  const { part, why } = usePart(true);
  // Asked for beside the part, so that the answers do not wait for it.
  usePlace(own.place);
  useAnswer<Rows>(belowOf(own.place));
  if (part) return <part.OnePage {...own} />;
  if (why !== undefined) return <p role="alert">This part of the app did not come. Load the page again.</p>;
  return <p className="soft opening">Opening…</p>;
}
