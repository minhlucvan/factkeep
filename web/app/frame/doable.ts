import type { Role } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import { COMMANDS, type Command } from "../commands.ts";

type Doable = Command & { sign: SignName };

const ALL = COMMANDS.filter((one): one is Doable => one.sign !== undefined);
const ROLES: readonly Role[] = ["read", "work", "approve", "manage"];

/** Whether the words begin the name of what one can do, so that whoever types them means it and no page. */
export const isMeant = (words: string, name: string): boolean => words.trim().length > 1 && name.toLowerCase().startsWith(words.trim().toLowerCase());

/** What this person can do from the box to find. With words, each of them has to begin one of its own words. */
export function doable(words: string, role: Role): readonly Doable[] {
  const typed = words.toLowerCase().split(/\s+/).filter(Boolean);
  return ALL.filter(({ name, also = "", from = "read" }) => {
    const own = `${name} ${also}`.toLowerCase().split(" ");
    return ROLES.indexOf(role) >= ROLES.indexOf(from) && typed.every((word) => own.some((one) => one.startsWith(word)));
  });
}
