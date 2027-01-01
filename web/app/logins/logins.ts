import type { AtWork, Keys, Role } from "../../client/shapes.ts";
import { signInLinkTitle, signInLinkWords } from "../../design/sign-in-link.ts";
import { isAgent, nameOf } from "../words.ts";

export type Key = Keys["keys"][number];

export const isGood = ({ ended_at, ends_at }: Key, now: number): boolean => !ended_at && (!ends_at || Date.parse(ends_at) > now);

/** Every good key that came from this one, and so ends with it. */
export function cameFrom(id: string, all: readonly Key[], now: number): Key[] {
  const [found, seen] = [[] as Key[], new Set([id])];
  const look = (parent: string) => {
    for (const one of all) {
      if (one.parent !== parent || seen.has(one.id) || !isGood(one, now)) continue;
      seen.add(one.id);
      found.push(one);
      look(one.id);
    }
  };
  look(id);
  return found;
}

export type Holder = {
  name: string;
  good: Key[];
  ended: number;
  /** The person who took the name of this agent. */
  owner: string | null;
  /** So many good keys for this name are of someone else. Taking a name does not end them. */
  before: number;
};

/** Who has keys, people first. */
export function holdersOf(all: readonly Key[], owners: ReadonlyMap<string, string | null>, now: number): Holder[] {
  const byName = new Map<string, Key[]>();
  for (const one of all) byName.set(one.name, [...(byName.get(one.name) ?? []), one]);
  const holders = [...byName].map(([name, keys]) => {
    const good = keys.filter((one) => isGood(one, now));
    const owner = owners.get(name) ?? null;
    return { name, good, ended: keys.length - good.length, owner, before: owner ? good.filter((one) => one.owner !== owner).length : 0 };
  });
  return holders.sort((one, two) => Number(isAgent(one.name)) - Number(isAgent(two.name)) || (one.name < two.name ? -1 : 1));
}

/** The server gives an agent no other right, so none is offered. */
export const rolesFor = (name: string): Role[] => (isAgent(name.trim()) ? ["work", "read"] : ["work", "read", "approve", "manage"]);

/** What the window that shows a key made by hand calls it: a sign-in link for a person, a key for an agent or a computer. */
export function madeKeyWords(name: string, origin: string): { title: string; says: string } {
  const called = nameOf(name);
  return isAgent(name)
    ? { title: `The key of ${called}`, says: "Copy it now. Nobody can see it again, also not here." }
    : { title: signInLinkTitle(called), says: signInLinkWords(called, origin) };
}

export type AgentAtWork = AtWork["agents"][number];

/** Which version of an agent holds, and what a newer one waits for. `compare` is the version to lay the newest beside. */
export function standsOf({ version, approved, standing, taken_back }: Pick<AgentAtWork, "version" | "approved" | "standing" | "taken_back">): { says: string; compare: number | null } {
  if (!version) return { says: "It has no description of itself.", compare: null };
  const holds = approved ? `Version ${approved} is approved.` : taken_back ? "A person took back every approved version, so it gets no task until one is approved." : "No version is approved.";
  if (approved === version) return { says: holds, compare: null };
  return { says: `${holds} Version ${version} ${standing === "refused" ? "was refused" : "waits for a person"}.`, compare: approved ?? null };
}
