import { useEffect, useState } from "react";

import { Refusal } from "../../client/wire.ts";
import { isUnknown, whyOf } from "../words.ts";

/** What stands there until the first answer is here. */
export function Waiting({ why }: { why: unknown }) {
  if (isUnknown(why)) return null;
  return why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{whyOf(why)}</p>;
}

/** After so many milliseconds it is no moment any more, and a person wants to know why. */
const LONG = 5_000;

/** Whether asking again can help. */
export const canPass = (why: unknown): boolean => !(why instanceof Refusal) || why.isPassing;

/** What a list at the side says before its first answer. The app asks again by itself, so what can pass gets its reason only
 * when it takes long. */
export function waitsSo(why: unknown, what: string, isLong: boolean): string | undefined {
  if (isUnknown(why)) return undefined;
  return why === undefined || (canPass(why) && !isLong) ? `Opening ${what}…` : whyOf(why);
}

/** The line of a list at the side that has no answer yet. Without it, somebody could think that their pages are gone. */
export function WaitsAtSide({ why, what }: { why: unknown; what: string }) {
  const [isLong, setLong] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setLong(true), LONG);
    return () => clearTimeout(timer);
  }, []);
  const says = waitsSo(why, what, isLong);
  return says && (
    <li className="soft empty opening">
      <span role="status">{says}</span>
    </li>
  );
}
