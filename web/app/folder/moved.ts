import type { NewValue } from "../../client/shapes.ts";
import { ago, large, lastPart, nameOf, placeName } from "../words.ts";

/** What a value of another page is, what it was, and who changed it and when. Nobody knows who changed a file on a
 * computer, so then the folder stands there. */
export function toldOf({ key, title, name, was, now, by, at, folder }: NewValue, today: number): { of: string; was: string; open: string } {
  const page = title ?? placeName(key);
  const whom = folder ? `the folder ${lastPart(folder)}` : (by?.agent ?? by?.person) && nameOf((by?.agent ?? by?.person)!);
  const changed = at ? ` Changed ${ago(Date.parse(at), today)}${whom ? ` by ${whom}` : ""}.` : "";
  return {
    of: name ? `${large(name)} of ${page}` : page,
    was: (now === null ? "Nobody can tell what these words say now." : `Was ${was}.`) + changed,
    open: `Open ${page}`,
  };
}
