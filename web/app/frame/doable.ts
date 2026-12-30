import type { SignName } from "../../design/signs.tsx";
import type { Command } from "../commands.ts";

export type Doable = Command & { sign: SignName };

/** Whether the words begin the name of what one can do, so that whoever types them means it and no page. */
export const isMeant = (words: string, name: string): boolean => words.trim().length > 1 && name.toLowerCase().startsWith(words.trim().toLowerCase());

/** What can be done from the box to find, of all that can be done now. With words, each of them has to begin one of its own
 * words. */
export function doable(words: string, now: readonly Command[]): { here: readonly Doable[]; anywhere: readonly Doable[] } {
  const typed = words.toLowerCase().split(/\s+/).filter(Boolean);
  const all = now.filter((one): one is Doable => {
    if (one.sign === undefined || (one.asked && !typed.length)) return false;
    const own = `${one.name} ${one.also ?? ""}`.toLowerCase().split(/[ ,]+/);
    return typed.every((word) => own.some((one) => one.startsWith(word)));
  });
  return { here: all.filter(({ where }) => where !== "everywhere"), anywhere: all.filter(({ where }) => where === "everywhere") };
}
