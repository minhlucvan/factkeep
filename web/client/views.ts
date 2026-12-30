import type { Kind } from "./shapes.ts";

// What `/v1/ask/view` answers: `crates/team/src/shapes/views.rs`. Every value was worked out for the one who asked.

/** One value. Without words it is empty, and `why` says why nobody can work it out. */
export type ShownValue = { words?: string[]; unit?: string; leads?: (string | null)[]; why?: string };
export type ShownColumn = { name: string; type: Kind; unit?: string };
/** A page, or a group. `group` is its place in the groups of a board. */
export type ShownRow = { page?: string; icon?: string; color?: string; cells: ShownValue[]; group?: number };
/** What must be known to read it right. `page` is there if it is about one page that this reader may open. */
export type ShownNote = { words: string; page?: string };
export type ViewLook = "number" | "table" | "board" | "cards" | "list" | "calendar" | "bars" | "line" | "progress" | "text" | "columns" | "stack" | "view" | "html";
export type Shown = {
  look: ViewLook;
  label?: string;
  value?: ShownValue;
  of?: ShownValue;
  columns?: ShownColumn[];
  by?: number;
  rows?: ShownRow[];
  groups?: string[];
  more?: number;
  mark?: ShownValue;
  text?: string;
  /** The file of an `html` look, such as `index.html`. */
  file?: string;
  view?: ShownView;
  in?: Shown[];
  notes?: ShownNote[];
};
export type ViewSetting = { name: string; label: string; type: Kind; unit?: string; choices?: string[]; now?: string | number | boolean };
export type ViewWaits = { version: number; by: string; at: string; reads: string; reads_more?: string[] };
/** One line of `/v1/views`. `waits` is the version that waits, for whoever may see it. `yours` is the reader's own, only for them. */
export type ViewLine = { view: string; title: string; approved?: number; waits?: number; is_off?: true; top_of?: string; yours?: true };
export type ViewList = { views: ViewLine[] };
/** A view as one reader sees it. `yours` marks the reader's own view; `has_mine` says they keep one; `all_changed` is when
 * the view for all changed after it. `tables` are each read as a table, when the view has an `html` look: the fallback that is
 * always there for whoever cannot use the page. */
export type ShownView = { view?: { key: string; version: number }; title: string; at: string; is_off?: true; waits?: ViewWaits | undefined; can_set?: ViewSetting[]; show?: Shown[]; tables?: Shown[]; problems?: string[]; file?: string; yours?: true; has_mine?: true; all_changed?: string };
