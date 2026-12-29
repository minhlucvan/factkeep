import { VIEWS, type Mode, type ViewName } from "./choosing.ts";

/** Where one is in the graph. `of` is the key of the chosen thing, and `place` stands there if only one place was asked. */
export type Where = { mode: Mode; view: ViewName; of: string | null; place: string | null };

const isView = (word: string | null): word is ViewName => word !== null && Object.hasOwn(VIEWS, word);

/** What the address says. A trace has no views, and a word that nobody knows is as if it did not stand there. */
export function whereIn(query: URLSearchParams): Where {
  const [mode, view] = [query.get("look") === "trace" ? ("trace" as const) : ("map" as const), query.get("view")];
  return { mode, view: mode === "map" && isView(view) ? view : "all", of: query.get("of"), place: query.get("in") };
}

export function addressTo({ mode, view, of, place }: Where): string {
  const words = String(new URLSearchParams({ ...(place && { in: place }), ...(mode === "trace" && { look: "trace" }), ...(mode === "map" && view !== "all" && { view }), ...(of && { of }) }));
  return `/graph${words && `?${words}`}`;
}
