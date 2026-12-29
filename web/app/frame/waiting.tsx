import { isUnknown, whyOf } from "../words.ts";

/** What stands there until the first answer is here. */
export function Waiting({ why }: { why: unknown }) {
  if (isUnknown(why)) return null;
  return why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{whyOf(why)}</p>;
}
