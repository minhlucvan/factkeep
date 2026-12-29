import type { ChangedThing } from "../../client/shapes.ts";
import { ownThing, taskAddress } from "../journal/index.tsx";
import { nameOf, placeName } from "../words.ts";

const TASK = { open: "opened", claimed: "claimed", waiting: "asks a person about", done: "finished", dropped: "dropped" } as const;

/** The page that a mandate was asked about. What the mandate said is kept below its address. */
const ruledOn = (key: string): string | undefined => /^sys\/reviews\/(.+)\/ruling$/.exec(key)?.[1];

/** What people call it. Without a title it has the words of its address, and never the address. */
const called = (key: string, title?: string | null): string => (title && title !== key ? title : (ownThing(key) ?? placeName(key)));

/** Who did what to a thing last, and where that is. */
export function did({ key, version, by, is, title, state, act, of }: ChangedThing): { who: string; act: string; name: string; to: string } {
  const name = by.person ?? by.agent;
  const who = name ? nameOf(name) : "someone";
  if (is === "task") return { who, act: TASK[state ?? "open"], name: called(key, title), to: taskAddress(key) };
  if (is === "review" && of && act) {
    const words = act === "approve" ? "approved" : act === "refuse" ? "refused" : version > 1 ? "settled a comment on" : "commented on";
    return { who, act: words, name: `${called(of.key)}, version ${of.version}`, to: `/w/${of.key}?v=${of.version}` };
  }
  const ruled = ruledOn(key);
  if (ruled) return { who, act: "asked a mandate about", name: called(ruled), to: `/w/${ruled}` };
  return { who, act: version === 1 ? "made" : `wrote version ${version} of`, name: called(key, title), to: `/w/${key}` };
}
