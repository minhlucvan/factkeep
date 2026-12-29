import type { Role } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";

type Doable = { id: string; name: string; sign: SignName; /** Other words that people look for. */ also?: string; from?: Role };

const ALL: readonly Doable[] = [
  { id: "page", name: "New page", sign: "plus", from: "work" },
  { id: "task", name: "New task", sign: "list", also: "give work agent", from: "work" },
  { id: "invite", name: "Invite somebody", sign: "people", also: "add person agent member key", from: "work" },
  { id: "settings", name: "Settings", sign: "settings", also: "look colours dark light account computers sign out" },
  { id: "plugins", name: "Connect a plugin", sign: "plug", also: "tools", from: "work" },
  { id: "graph", name: "Open the graph", sign: "graph", also: "map" },
];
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
