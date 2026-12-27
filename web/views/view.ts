// A view as `crates/contract/src/collection.rs` has it. `cases.json` is read by the tests here and by those of
// `crates/core`, so the rules in both stay the same.

export const LAYOUTS = ["table", "board", "gallery", "list", "calendar"] as const;
export type Layout = (typeof LAYOUTS)[number];

export const TESTS = ["is", "is_not", "has", "filled", "empty", "missing", "unfit", "over", "under"] as const;
export type Test = (typeof TESTS)[number];

/** What one property shall be. `choice` is the id of a choice, and stands instead of a value. */
export type Ask = { property: string; test: Test; value?: string; choice?: string };

export type Condition = { all: Condition[] } | { any: Condition[] } | { not: Condition } | Ask;

/** Without a property, it is the title. */
export type Order = { property?: string; down?: boolean };

export type View = {
  id: string;
  name: string;
  layout: Layout;
  by?: string;
  only?: Condition;
  sort?: Order[];
  hide?: string[];
  order?: string[];
};

export type Choice = { id: string; word: string; removed?: boolean };
export type Property = { id: string; name?: string; field: string; choices?: Choice[]; removed?: boolean };

/** Stands before the word of a field that nobody described yet, where else an id would stand. */
const BY_WORD = "field:";
const MOST_ASKED = 50;
const MOST_LEVELS = 4;

const inner = (only: Condition): Condition[] | undefined =>
  "all" in only ? only.all : "any" in only ? only.any : "not" in only ? [only.not] : undefined;

const asks = (only: Condition): Ask[] => inner(only)?.flatMap(asks) ?? [only as Ask];
const levels = (only: Condition): number => {
  const below = inner(only);
  return below ? 1 + Math.max(0, ...below.map(levels)) : 0;
};
const hasEmpty = (only: Condition): boolean => {
  const below = inner(only);
  return !!below && (below.length === 0 || below.some(hasEmpty));
};

/** Why nobody can ask this, or nothing. */
export function problem(only: Condition): string | undefined {
  const [asked, deep] = [asks(only).length, levels(only)];
  if (asked > MOST_ASKED) return `This has ${asked} conditions, and at most ${MOST_ASKED} can be asked.`;
  if (deep > MOST_LEVELS) {
    return `This has ${deep} levels of "and", "or" and "not", and at most ${MOST_LEVELS} are possible.`;
  }
  return hasEmpty(only) ? "A group has no condition: fill it or take it out." : undefined;
}

/** Something that a view asks for and that is no longer there, with its name if that is still known. */
export type Gone =
  | { is: "property"; id: string; name?: string }
  | { is: "choice"; id: string; property: string; name?: string }
  /** Several properties have this id. */
  | { is: "double"; id: string; names: string[] };

const called = ({ name, field }: Property): string => name ?? field;

/** What this view asks for and is gone. As long as there is something, its rows would be a wrong answer. */
export function gone(view: View, properties: Property[]): Gone[] {
  const found = new Map<string, Gone>();
  const add = (one: Gone) => void found.set(JSON.stringify(one), one);
  const property = (id: string): Gone | undefined => {
    if (id.startsWith(BY_WORD)) return undefined;
    const [one, ...more] = properties.filter((property) => property.id === id);
    if (!one) return { is: "property", id };
    if (more.length) return { is: "double", id, names: [one, ...more].map(called) };
    return one.removed ? { is: "property", id, name: called(one) } : undefined;
  };
  for (const ask of view.only ? asks(view.only) : []) {
    const missing = property(ask.property);
    if (missing) add(missing);
    else if (ask.choice !== undefined) {
      const of = properties.find((one) => one.id === ask.property);
      const choice = of?.choices?.find((one) => one.id === ask.choice);
      const name = choice && { name: choice.word };
      if (!choice || choice.removed) add({ is: "choice", id: ask.choice, property: ask.property, ...name });
    }
  }
  for (const id of [view.by, ...(view.sort ?? []).map((one) => one.property)]) {
    const missing = id === undefined ? undefined : property(id);
    if (missing) add(missing);
  }
  return [...found.values()];
}

/** The view without what is gone. Shown only after a person pressed for it, and never as the answer to the view. */
export function without(view: View, gone: Gone[]): View {
  const isGone = (id: string) => gone.some((one) => one.is !== "choice" && one.id === id);
  const isAsked = ({ property, choice }: Ask) =>
    !isGone(property) && !gone.some((one) => one.is === "choice" && one.property === property && one.id === choice);
  const kept = (only: Condition): Condition | undefined => {
    if ("not" in only) {
      const not = kept(only.not);
      return not && { not };
    }
    if ("all" in only || "any" in only) {
      const left = ("all" in only ? only.all : only.any).map(kept).filter((one) => one !== undefined);
      return left.length === 0 ? undefined : "all" in only ? { all: left } : { any: left };
    }
    return isAsked(only) ? only : undefined;
  };
  const { only, by, sort, ...rest } = view;
  const left = only && kept(only);
  return {
    ...rest,
    ...(left && { only: left }),
    ...(by !== undefined && !isGone(by) && { by }),
    ...(sort && { sort: sort.filter((one) => one.property === undefined || !isGone(one.property)) }),
  };
}
