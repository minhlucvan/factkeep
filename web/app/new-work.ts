import { beginHere, firstKeys, willBegin } from "./page/index.tsx";
import { useGoing, useTelling } from "./using.tsx";
import { whyOf } from "./words.ts";

/** Begins work: opens its page, with the cursor in the title. The server hears of it with the first letter, and nobody else
 * before it is handed over. */
export function useNewWork(): (at?: { page?: string | null; who?: string }) => void {
  const { tell } = useTelling();
  const { go } = useGoing();
  return ({ page, who } = {}) => {
    // What the person types until the title is there is kept for it.
    firstKeys.keep();
    const { key, address } = beginHere({ below: page ?? "", who, tell: (why) => tell(whyOf(why)) });
    willBegin(key);
    go(address);
  };
}
