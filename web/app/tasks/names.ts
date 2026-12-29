import type { Called } from "../../client/shapes.ts";
import { calledOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { placeName } from "../words.ts";

/** So many the server names at once. */
const MOST = 200;

/** What people call these pages. Until that is here, the end of the address stands there. */
export function useNames(keys: readonly string[]): (key: string) => string {
  const all = [...new Set(keys)].toSorted().slice(0, MOST);
  const { value } = useAnswer<Called>(calledOf(all));
  return (key) => value?.names[key] ?? placeName(key);
}
