import { folderAddress, isKey, placeIn } from "./questions.ts";
import type { Place } from "./using.tsx";

const NAME = "beside";

/** The page that an address opens beside the one it leads to, and all else that it says. */
export function besideIn(query: URLSearchParams): { beside: string | undefined; rest: URLSearchParams } {
  const rest = new URLSearchParams(query);
  const beside = rest.get(NAME);
  rest.delete(NAME);
  return { beside: beside && isKey(beside) ? beside : undefined, rest };
}

/** This address with that page beside it, or with none. Only a page can have another one beside it. */
export function withBeside({ path, query }: Place, beside: string | undefined): string | undefined {
  const here = placeIn(path, query);
  if (!here) return undefined;
  const rest = [...besideIn(query).rest].filter(([name]) => name !== "in");
  return folderAddress(here, beside === undefined ? rest : [...rest, [NAME, beside]]);
}
