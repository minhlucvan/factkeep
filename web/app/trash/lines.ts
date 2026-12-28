import type { Page, Trash } from "../../client/shapes.ts";
import type { MenuGroup } from "../../design/menu.tsx";
import { lookOf } from "../looks.ts";
import { namesIn } from "../words.ts";

/** What stands before the key of a page, so that no page has the name of something else in the menu. */
export const PAGE = "page:";

type How = {
  /** So many newer ones are in the parts before this one. */
  before: number;
  mayWrite: boolean;
  /** Why there is no answer. */
  why?: string;
};

/** What stands in the menu of the trash. */
export function linesOf(trash: Trash | undefined, { before, mayWrite, why }: How): MenuGroup[] {
  if (!trash) return [{ name: why ?? "One moment…", items: [] }];
  const { pages, total, next } = trash;
  const nameOf = namesIn(pages.map((page) => ({ key: page.key, page, written: null })));
  const items = pages.map((page) => ({ id: PAGE + page.key, name: nameOf(page.key), look: lookOf(page.key, page), isOff: !mayWrite }));
  const older = next ? total - before - pages.length : 0;
  const further = [...(before ? [{ id: "newest", name: "The newest", isStay: true }] : []), ...(older > 0 ? [{ id: "older", name: `${older.toLocaleString("en-GB")} older`, isStay: true }] : [])];
  const says = items.length ? (mayWrite ? "Click to bring back" : "You can read here, but not bring a page back") : before ? "Nothing is left here" : "The trash is empty";
  return [{ name: says, items }, ...(further.length ? [{ items: further }] : [])];
}

/** What a person reads before a page goes to the trash: that its file goes too, and that what is in the page does not. */
export function goesToo({ from_file }: Pick<Page, "from_file">, isEmpty: boolean): { says?: string } {
  const file = from_file as { path: string } | null | undefined;
  const says = [file && `Its file ${file.path} goes to the trash of that computer too`, !isEmpty && "What is in it stays there"].filter(Boolean).join(". ");
  return says ? { says } : {};
}
