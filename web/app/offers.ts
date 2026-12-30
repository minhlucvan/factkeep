import type { SignName } from "../design/signs.tsx";
import type { KindList } from "../client/shapes.ts";
import type { ViewLine } from "../client/views.ts";
import { BLOCKS } from "./blocks.ts";
import { manyOf } from "./words.ts";

/** What else can be added to a page, beside a block of its text. */
export type Beyond = {
  /** Opens the window for a new page in this one. */
  onPage?: (() => void) | undefined;
  /** Opens a line for a new property. */
  onProperty?: (() => void) | undefined;
  /** Lets the person choose files: for the end of the page, or for where they write. */
  onFile?: ((isAtEnd: boolean) => void) | undefined;
  onTab: () => void;
  /** Says what was done, with the way back. */
  onAdded: (undo: () => void) => void;
};
export type Offer = { id: string; name: string; sign: SignName; says?: string; also?: string };

const HERE: readonly Offer[] = [
  { id: "put tasks", sign: "list", name: "Tasks", says: "Of this page and all below it", also: "to do" },
  { id: "list", sign: "table", name: "A list of …", says: "A table, a board or cards", also: "table board gallery collection database" },
  { id: "put pages", sign: "doc", name: "Pages in here", also: "list folder" },
];
const VIEW: Offer = { id: "view", sign: "gallery", name: "A view", says: "Numbers, tables and charts", also: "chart graph dashboard number calendar" };

/** All that "/" and "Add to this page" offer: what stands by itself first, and then the blocks. A view only if there is one. */
export const offersFor = ({ onPage, onProperty, onFile }: Pick<Beyond, "onPage" | "onProperty" | "onFile">, hasViews = false): readonly Offer[] => [
  ...HERE,
  ...(hasViews ? [VIEW] : []),
  { id: "link", sign: "link", name: "A link to a page", says: "Or type @ or [[ and its name", also: "mention page" },
  ...(onFile ? [{ id: "file", sign: "out" as const, name: "File", says: "From your computer", also: "upload pdf excel word picture image attachment" }] : []),
  ...(onPage ? [{ id: "page", sign: "plus" as const, name: "A new page inside" }] : []),
  ...(onProperty ? [{ id: "property", sign: "number" as const, name: "A property", also: "field value" }] : []),
  { id: "tab", sign: "window", name: "A tab", says: "A text of its own on this page" },
  ...BLOCKS,
];

/** What a list can show: all pages, or those of one kind. */
export const listsOf = (kinds: KindList["kinds"] = []): readonly Offer[] => [
  { id: "put table", sign: "doc", name: "All pages in here" },
  ...kinds.map(({ key, name }): Offer => ({ id: `put table ${key.split("/").at(-1)}`, sign: "table", name: manyOf(name) })),
];

/** The views that can stand on a page. One that nobody said yes to would show nothing to the others. */
export const viewsOf = (views: readonly ViewLine[] = []): readonly Offer[] => views.filter(({ approved, is_off }) => approved !== undefined && !is_off).map(({ view, title }) => ({ id: `put view ${view}`, sign: "gallery", name: title }));
