import { LAYOUTS, problem, TESTS, type Ask, type Condition, type Order, type View } from "./view.ts";

/** Names and values behind the `?` of an address, in their order. */
export type Query = readonly (readonly [name: string, value: string])[];

export type Read = { view: View; isChanged: boolean } | { problem: string };

const same = (one: unknown, two: unknown): boolean => JSON.stringify(one) === JSON.stringify(two);

/** The parts of a view that may stand in an address. An empty value says that the saved view has it, and this one not. */
const parts = ({ layout, by, only, sort, hide, order }: View): Record<string, string[]> => ({
  layout: [layout],
  by: [by ?? ""],
  only: [only ? JSON.stringify(tidy(only)) : ""],
  sort: several(sort?.map(({ property, down }) => `${down ? "down" : "up"}${property === undefined ? "" : `:${property}`}`)),
  hide: several(hide),
  order: several(order),
});
const several = (all: string[] = []): string[] => (all.length ? all : [""]);

/** Only what counts, in one order. */
function tidy(only: Condition): Condition {
  if ("all" in only) return { all: only.all.map(tidy) };
  if ("any" in only) return { any: only.any.map(tidy) };
  if ("not" in only) return { not: tidy(only.not) };
  const { property, test, value, choice } = only;
  return { property, test, ...(value && { value }), ...(choice !== undefined && { choice }) };
}

/** What stands in the address for this view: which one it is, and what the person changed in it. */
export function toAddress(saved: View, shown: View): Query {
  const [before, now] = [parts(saved), parts(shown)];
  const changed = Object.keys(now).filter((name) => !same(now[name], before[name]));
  return [["view", saved.id], ...changed.flatMap((name) => now[name]!.map((value) => [name, value] as const))];
}

/** The view that an address asks for. Anyone can write an address, so nothing in it is taken as it is. */
export function fromAddress(query: Query, views: readonly View[]): Read {
  const all = (name: string) => query.filter(([one]) => one === name).map(([, value]) => value);
  const id = all("view")[0];
  const saved = id === undefined ? views[0] : views.find((view) => view.id === id);
  if (!saved) return { problem: "This view is no longer there. Choose another one." };
  const view: View = { ...saved };
  const [layout, by, only] = [all("layout")[0], all("by")[0], all("only")[0]];
  const wrong = { problem: "A part of this address cannot be read. Open the view and choose again." };

  if (layout !== undefined) {
    const known = LAYOUTS.find((one) => one === layout);
    if (!known) return wrong;
    view.layout = known;
  }
  if (by !== undefined) put(view, "by", by || undefined);
  if (only !== undefined) {
    const read = only === "" ? undefined : condition(parsed(only), 0);
    if (read === null) return wrong;
    const why = read && problem(read);
    if (why) return { problem: why };
    put(view, "only", read);
  }
  if (all("sort").length) {
    const sort = all("sort").filter(Boolean).map(order);
    if (sort.includes(null)) return wrong;
    view.sort = sort as Order[];
  }
  for (const name of ["hide", "order"] as const) {
    if (all(name).length) view[name] = all(name).filter(Boolean);
  }
  return { view, isChanged: !same(parts(view), parts(saved)) };
}

function put<Name extends "by" | "only">(view: View, name: Name, value: View[Name]): void {
  if (value === undefined) delete view[name];
  else view[name] = value;
}

function order(words: string): Order | null {
  const [, way, property] = /^(up|down)(?::(.+))?$/su.exec(words) ?? [];
  if (!way) return null;
  return { ...(property !== undefined && { property }), ...(way === "down" && { down: true }) };
}

function parsed(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** Far more than a view may have. It only keeps an address from filling the memory. */
const DEEPEST = 20;

/** `null` if it is no condition. */
function condition(said: unknown, depth: number): Condition | null {
  if (typeof said !== "object" || said === null || Array.isArray(said) || depth > DEEPEST) return null;
  const names = Object.keys(said);
  const own = said as Record<string, unknown>;
  const each = (list: unknown): Condition[] | null => {
    if (!Array.isArray(list)) return null;
    const read = list.map((one) => condition(one, depth + 1));
    return read.includes(null) ? null : (read as Condition[]);
  };
  if (names.length === 1 && names[0] === "all") {
    const all = each(own.all);
    return all && { all };
  }
  if (names.length === 1 && names[0] === "any") {
    const any = each(own.any);
    return any && { any };
  }
  if (names.length === 1 && names[0] === "not") {
    const not = condition(own.not, depth + 1);
    return not && { not };
  }
  const { property, test, value, choice } = own;
  const isOne =
    names.every((name) => ["property", "test", "value", "choice"].includes(name)) &&
    typeof property === "string" &&
    TESTS.some((one) => one === test) &&
    [value, choice].every((one) => one === undefined || typeof one === "string");
  return isOne ? (tidy(own as Ask) as Ask) : null;
}
