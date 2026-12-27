import { whyOf } from "../words.ts";

/** What stands there until the first answer is here. */
export function Waiting({ why }: { why: unknown }) {
  return why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{whyOf(why)}</p>;
}
