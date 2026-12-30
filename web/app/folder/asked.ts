import type { Column, Held, Kind, RowGroup, Rows as Answer } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import { fromAddress, toAddress } from "../../views/address.ts";
import type { Ask, Condition, Layout, Order, Property, Test, View } from "../../views/view.ts";
import { folderAddress } from "../questions.ts";
import { dayWords, nameInWords, nameOf, placeName } from "../words.ts";

export type Rows = Answer<View, Property>;

// ---- Its views ----

/** What each way to draw a view is called. */
export const LAYOUT: Record<Layout, { name: string; sign: SignName }> = {
  table: { name: "Table", sign: "table" },
  board: { name: "Board", sign: "board" },
  gallery: { name: "Cards", sign: "gallery" },
  list: { name: "List", sign: "list" },
  calendar: { name: "Calendar", sign: "calendar" },
};
/** What a property can hold. */
export const KIND: Record<Kind, { name: string; sign: SignName }> = {
  words: { name: "Words", sign: "text" },
  number: { name: "Number", sign: "number" },
  date: { name: "Day", sign: "calendar" },
  date_time: { name: "Day and time", sign: "clock" },
  check: { name: "Yes or no", sign: "tick" },
  choice: { name: "One of a few", sign: "choice" },
  status: { name: "How far it is", sign: "choice" },
  many: { name: "Several", sign: "list" },
  page: { name: "Page", sign: "link" },
  who: { name: "Person or agent", sign: "person" },
  file: { name: "File", sign: "doc" },
};
export const isChoice = (kind: Kind | undefined): boolean => kind === "choice" || kind === "status" || kind === "many";

/** Before anybody saved a view there is one all the same. Give the answer to a question that names no view. */
export const viewsOf = ({ collection, view }: Rows): readonly View[] => (collection.views?.length ? collection.views : [view]);

/** A view from before views had ids is known by its name. */
const known = (view: View): View => ({ ...view, id: view.id || view.name });

export function addressOf(place: string, views: readonly View[], saved: View, shown: View): string {
  const [which, ...changed] = toAddress(known(saved), known(shown));
  const isFirst = views[0] === saved || known(views[0] ?? saved).id === known(saved).id;
  return folderAddress(place, [...(isFirst || !which ? [] : [which]), ...changed]);
}

/** `saved` is what everybody sees, and `view` is that with what this person changed. */
export function readView(query: URLSearchParams, views: readonly View[]): { view: View; saved: View; isChanged: boolean } | { problem: string } {
  const all = views.map(known);
  const named = (value: string) => (all.some(({ id }) => id === value) ? value : (all.find(({ name }) => name === value)?.id ?? value));
  const read = fromAddress([...query].map(([name, value]) => [name, name === "view" ? named(value) : value] as const), all);
  if ("problem" in read) return read;
  const saved = views[all.findIndex(({ id }) => id === read.view.id)] ?? read.view;
  return { view: { ...read.view, id: saved.id }, saved, isChanged: read.isChanged };
}

/** Where a view stands that this person just changed. The first one of a folder gets its id only when it is kept, so until
 * then its place says which one is meant. */
export function whereIs({ id, at }: { id: string; at: number }, views: readonly View[]): number {
  const found = views.findIndex((one) => one.id === id);
  return found < 0 ? at : found;
}

export function freeName(name: string, taken: readonly string[]): string {
  const next = Array.from({ length: taken.length + 1 }, (_, at) => (at ? `${name} ${at + 1}` : name));
  return next.find((one) => !taken.includes(one)) ?? name;
}

const isNone = (value: unknown): boolean => value === undefined || (Array.isArray(value) && value.length === 0);
const tidy = (view: View): View => Object.fromEntries(Object.entries(view).filter(([, value]) => !isNone(value))) as View;

/** How many pages the view has. The server says only how many have the words, so the groups are counted if all of them are
 * here and no page can stand in two. */
export function countOf({ view, columns, groups, total, next }: Rows): number | null {
  if (total === null || next || view.layout === "calendar" || columnOf(columns, view.by)?.kind === "many") return total;
  return groups.reduce((sum, { count }) => sum + count, 0);
}

// ---- Its properties ----

export const isOf = (id: string, { id: own, name }: Column): boolean => id === own || id === `field:${name}`;
export const columnOf = (columns: readonly Column[], id: string | undefined): Column | undefined => (id === undefined ? undefined : columns.find((one) => isOf(id, one)));
/** What people read above it. */
export const calledIn = ({ called, name, isExact }: Column & { isExact?: boolean }): string => (isExact ? name : called === name ? nameInWords(name) : called);
/** Where two would look the same, both are called as they are written. */
export function apart(columns: readonly Column[]): Column[] {
  const words = columns.map((one) => calledIn(one).toLowerCase());
  return columns.map((one, at) => (words.indexOf(words[at]!) !== words.lastIndexOf(words[at]!) ? { ...one, isExact: true } : one));
}

/** Stands there only when somebody asks for it: a property that no page fills. The server keeps the look of a page out of
 * its properties, so a word that is called "icon" here is a property like any other. */
type Rare = { /** Only one page of those that are here has it. */ isRare?: boolean };
export const isQuiet = ({ empty, isRare }: Column & Rare): boolean => !!empty || !!isRare;
export const whyQuiet = (one: Column & Rare): string | undefined => (one.empty ? "Empty on every page" : one.isRare ? "Only one page has it" : undefined);
/** The word for what a page is that a file or a program wrote. Nobody chose it for the others here. */
const TYPE = "field:type";
/** Marks a type that a single page has, so that it makes no column for all of them. */
export const withRare = (columns: readonly Column[], groups: readonly Pick<RowGroup, "rows">[]): (Column & Rare)[] =>
  columns.map((one) => (one.id === TYPE && !one.empty && groups.reduce((sum, { rows }) => sum + rows.filter(({ fields }) => (fields[one.name] ?? null) !== null).length, 0) < 2 ? { ...one, isRare: true } : one));

/** Whether nothing lies in this page and nobody said how to show it. Then there is nothing to draw below its text. */
export const isBare = ({ all, collection: { views = [], properties = [] }, problem, unreadable = [] }: Rows): boolean =>
  all === 0 && !views.length && !properties.length && !problem && !unreadable.length;

/** Whether somebody said how to show the pages in this page. Pages that only lie below a text make no list of it. */
export const isCollection = ({ collection: { views = [], properties = [] } }: Rows): boolean => views.length > 0 || properties.length > 0;

/** Those that this view shows, in its order. */
export function columnsIn(columns: readonly Column[], { hide = [], order = [] }: View, asked: ReadonlySet<string>): readonly Column[] {
  const shown = columns.filter((one) => !hide.some((id) => isOf(id, one)) && (!isQuiet(one) || asked.has(one.id)));
  const place = (one: Column) => {
    const at = order.findIndex((id) => isOf(id, one));
    return at < 0 ? order.length : at;
  };
  return shown.toSorted((one, two) => place(one) - place(two));
}

/** Hides it, or shows it again. */
export function hidden(view: View, column: Column, isHidden: boolean): View {
  const others = (view.hide ?? []).filter((id) => !isOf(id, column));
  return tidy({ ...view, hide: isHidden ? [...others, column.id] : others });
}

const DAY = /^\d{4}-\d\d-\d\d$/;
export const isDay = (value: string): boolean => DAY.test(value) && !Number.isNaN(Date.parse(value)) && new Date(`${value}T00:00Z`).toISOString().startsWith(value);

/** People name the properties and the pages, and every object knows some names already, such as `constructor`. */
export const held = <Value>(all: Readonly<Record<string, Value>>, name: string): Value | undefined => (Object.hasOwn(all, name) ? all[name] : undefined);

const LINK = /^\[\[(.+)\]\]$/;
/** The server gives the names of so many at once. */
const MOST_NAMES = 100;
/** The pages that the values here lead to. */
export function linkedIn({ groups, columns }: Rows): string[] {
  const names = columns.filter(({ kind }) => kind === "page").map(({ name }) => name);
  const all = groups.flatMap(({ rows }) => rows).flatMap(({ fields }) => names.map((name) => held(fields, name)));
  const keys = all.flatMap((value) => (Array.isArray(value) ? value : typeof value === "string" ? [value] : [])).flatMap((value) => LINK.exec(value)?.[1] ?? []);
  return [...new Set(keys)].slice(0, MOST_NAMES);
}

/** A value as people read it. `called` has the names of pages. */
export function said(value: Held | undefined, kind: Kind, called: Readonly<Record<string, string>> = {}): string {
  if (value === null || value === undefined) return "";
  if (Array.isArray(value)) return value.map((one) => said(one, kind, called)).join(", ");
  if (typeof value === "object") return value.as_is;
  if (kind === "check") return value === "true" ? "Yes" : value === "false" ? "No" : value;
  if (kind === "date" && isDay(value)) return dayWords(value);
  // A link is one also where nobody said what the property holds.
  const [, page] = LINK.exec(value) ?? [];
  if (page) return held(called, page) ?? placeName(page);
  if (kind === "who") return nameOf(value);
  return value;
}

export const isTicked = (value: Held | undefined): boolean => value === "true";
/** "Checked", or "Not checked yet". */
export const tickWords = (column: Column, value: Held | undefined): string => {
  const name = calledIn(column);
  return isTicked(value) ? name : `Not ${name.slice(0, 1).toLowerCase()}${name.slice(1)} yet`;
};

/** So many lines of each group stand in a list at first. */
const IN_A_GROUP = 10;
/** How many pages of each group come at once. Without a number the server has its own. */
export const partOf = ({ layout, by }: View): number | undefined => (layout === "list" && by !== undefined ? IN_A_GROUP : undefined);

// ---- What it asks for ----

const TESTS: Record<Test, string> = { is: "is", is_not: "is not", has: "has the words", filled: "has a value", empty: "is empty", missing: "is not there", unfit: "does not fit", over: "is more than", under: "is less than" };
export const needsNothing = (test: Test): boolean => ["filled", "empty", "missing", "unfit"].includes(test);
const isDays = (kind: Kind | undefined): boolean => kind === "date" || kind === "date_time";

export const testInWords = (test: Test, kind: Kind | undefined): string => (isDays(kind) && test === "over" ? "is after" : isDays(kind) && test === "under" ? "is before" : TESTS[test]);

/** What one can ask of a property, the most likely first. */
export function testsOf(kind: Kind): readonly Test[] {
  if (kind === "number" || isDays(kind)) return ["is", "over", "under", "is_not", "filled", "empty"];
  if (kind === "words" || kind === "file" || kind === "page") return ["has", "is", "is_not", "filled", "empty"];
  return ["is", "is_not", "filled", "empty"];
}

/** The values to choose from, each with what stands in the view for it. */
export function offersOf({ kind, values = [], choices = [] }: Column): readonly { name: string; ask: Pick<Ask, "value" | "choice"> }[] {
  if (kind === "check") return ["true", "false"].map((value) => ({ name: said(value, kind), ask: { value } }));
  const described = new Set(choices.map(({ word }) => word));
  return [...choices.map(({ id, word }) => ({ name: word, ask: { choice: id } })), ...values.filter((word) => !described.has(word)).map((value) => ({ name: said(value, kind), ask: { value } }))];
}

export function inWords(only: Condition, columns: readonly Column[]): string {
  const each = (all: readonly Condition[], between: string) => all.map((one) => ("property" in one || "not" in one ? inWords(one, columns) : `(${inWords(one, columns)})`)).join(between);
  if ("all" in only) return each(only.all, " and ");
  if ("any" in only) return each(only.any, " or ");
  if ("not" in only) return `not (${inWords(only.not, columns)})`;
  const column = columnOf(columns, only.property);
  const name = column ? calledIn(column) : only.property;
  const value = only.choice === undefined ? said(only.value, column?.kind ?? "words") : (column?.choices?.find(({ id }) => id === only.choice)?.word ?? only.choice);
  return `${name} ${testInWords(only.test, column?.kind)}${needsNothing(only.test) ? "" : ` ${value}`}`;
}

/** The conditions that all have to hold, one by one. */
export const pillsOf = (only: Condition | undefined): readonly Condition[] => (!only ? [] : "all" in only ? only.all : [only]);
export function withPills({ only: _, ...view }: View, pills: readonly Condition[]): View {
  return pills.length > 0 ? { ...view, only: { all: [...pills] } } : view;
}

const isBy = (order: Order | undefined, property: string | undefined): boolean => order !== undefined && order.property === property;
/** Sorts by this alone. If it does so already, it turns around. Without a property, by the title. */
export function sorted(view: View, property: string | undefined, isDown = isBy(view.sort?.[0], property) && !view.sort?.[0]?.down): View {
  return { ...view, sort: [{ ...(property !== undefined && { property }), ...(isDown && { down: true }) }] };
}

/** The kinds that can make the groups of a board, or the days of a calendar. */
const canBe = (layout: Layout, { kind, values, empty }: Column): boolean => (layout === "calendar" ? isDays(kind) : isChoice(kind) || kind === "check" || (!empty && !!values?.length));

/** Draws it in another way. A board needs groups and a calendar needs days, so the first property that fits is taken. Hardly
 * anyone wants a group for each day, so the day stays behind when a calendar becomes something else. */
export function withLayout({ ...view }: View, layout: Layout, columns: readonly Column[]): View {
  if (view.layout === "calendar" && layout !== "calendar") delete view.by;
  const own = columnOf(columns, view.by);
  const isFine = layout === "calendar" ? own && canBe(layout, own) : layout !== "board" || own;
  if (isFine) return { ...view, layout };
  const { by: _, ...rest } = view;
  const first = columns.find((one) => canBe(layout, one) && !one.empty) ?? columns.find((one) => canBe(layout, one));
  return { ...rest, layout, ...(first && { by: first.id }) };
}
export const withGroups = ({ by: _, ...view }: View, by: string | undefined): View => (by === undefined ? view : { ...view, by });
/** What can make the groups of this view. */
export const groupers = (layout: Layout, columns: readonly Column[]): readonly Column[] => columns.filter((one) => layout !== "calendar" || canBe(layout, one));

// ---- A month ----

const WEEK = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const monthName = new Intl.DateTimeFormat("en-GB", { month: "long", year: "numeric", timeZone: "UTC" });

/** `before` is how many days stand before the first one, in a week that begins with Monday. */
export function monthOf(month: string): { name: string; before: number; days: readonly { day: string; number: number; week: string }[]; last: string; next: string } {
  const [year = 0, number = 1] = month.split("-").map(Number);
  const at = (by: number, day = 1) => new Date(Date.UTC(year, number - 1 + by, day));
  const before = (at(0).getUTCDay() + 6) % 7;
  const days = Array.from({ length: at(1, 0).getUTCDate() }, (_, one) => ({ day: `${month}-${String(one + 1).padStart(2, "0")}`, number: one + 1, week: WEEK[(before + one) % 7] ?? "" }));
  return { name: monthName.format(at(0)), before, days, last: at(-1).toISOString().slice(0, 7), next: at(1).toISOString().slice(0, 7) };
}
