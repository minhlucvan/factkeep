import type { ChangedThing } from "../../client/shapes.ts";
import { taskAddress } from "../journal/index.tsx";
import { nameOf } from "../words.ts";

const TASK = { open: "opened", claimed: "claimed", waiting: "asks a person about", done: "finished", dropped: "dropped" } as const;

/** Who did what to a thing last, and where that is. */
export function did({ key, version, by, is, title, state, act, of }: ChangedThing): { who: string; act: string; name: string; to: string } {
  const name = by.person ?? by.agent;
  const who = name ? nameOf(name) : "someone";
  if (is === "task") return { who, act: TASK[state ?? "open"], name: title || key, to: taskAddress(key) };
  if (is === "review" && of && act) {
    const words = act === "approve" ? "approved" : act === "refuse" ? "refused" : version > 1 ? "settled a comment on" : "commented on";
    return { who, act: words, name: `${of.key}, version ${of.version}`, to: `/w/${of.key}?v=${of.version}` };
  }
  return { who, act: version === 1 ? "made" : `wrote version ${version} of`, name: title || key, to: `/w/${key}` };
}
