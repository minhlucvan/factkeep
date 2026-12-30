import type { MovedPlace, Page, Role } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import type { MenuGroup, MenuItem } from "../../design/menu.tsx";
import { ago, isAgent, mandateName, many, nameOf } from "../words.ts";

/** A page or a folder in the space, as a list or its own page knows it. */
export type OnePlace = {
  key: string;
  name: string;
  /** Nobody wrote a text for it. */
  isFolder: boolean;
  /** A mandate has a page of its own, where it is paused and changed. */
  isMandate?: boolean;
  /** Factkeep itself has it in this place, such as the handbook. It cannot go. */
  isFixed?: boolean;
};

export type WhatFor = {
  role: Role;
  isKept: boolean;
  /** The text itself, once it is here. Without `writes` this person may only read it. */
  page?: Pick<Page, "writes" | "by" | "at" | "from_file" | "trashed"> | undefined;
  /** What the app can do besides. */
  can: { tab: boolean; beside: boolean };
  now: number;
};

const mine = (all: readonly (MenuItem | false)[]): MenuItem[] => all.filter((one) => one !== false);

/** What one can do with a place, in the order of the design: to go there, to change it, and to take it away. The same stands
 * behind the three dots, a right click and the menu on the page. `more` are entries that only the page has. */
export function placeItems({ isFolder, isMandate = false, isFixed = false }: OnePlace, { role, isKept, page, can }: Omit<WhatFor, "now">, more: { change?: readonly MenuItem[]; last?: readonly MenuItem[] } = {}): MenuGroup[] {
  const writes = role !== "read" && !isMandate && (isFolder || page?.writes === true) && page?.trashed !== true;
  const file = (page?.from_file as { path: string } | null | undefined)?.path;
  const groups: MenuItem[][] = [
    mine([
      { id: "keep", name: isKept ? "Remove from favourites" : "Add to favourites", sign: "star" },
      can.tab && { id: "tab", name: "Open in a new tab", sign: "plus", hint: "⌘ click" },
      can.beside && { id: "beside", name: "Open beside", sign: "panel", isLeading: true },
    ]),
    mine([
      writes && { id: "rename", name: "Rename", sign: "pen", isLeading: true },
      ...(more.change ?? []),
      writes && !isFixed && { id: "move", name: "Move to", sign: "move", isStay: true },
      writes && !isFolder && { id: "copy", name: "Duplicate", sign: "copy" },
      { id: "link", name: "Copy link", sign: "link" },
    ]),
    [...(more.last ?? [])],
    mine([writes && !isFixed && { id: "trash", name: "Move to the trash", sign: "trash", isBad: true, ...(file && { says: `Its file ${file} goes to the trash of that computer too` }) }]),
  ];
  return groups.filter((items) => items.length > 0).map((items) => ({ items }));
}

/** The quiet line at the end: who was there last, or why so little can be done. */
export function footOf({ isFolder, isMandate }: OnePlace, { role, page, now }: Pick<WhatFor, "role" | "page" | "now">): string | undefined {
  if (isMandate) return "Open it to pause or change it";
  if (role === "read") return "You can read here, but not change it";
  if (isFolder || !page) return undefined;
  if (!page.writes) return "You can read this page, but not change it";
  const who = page.by.agent ?? page.by.person;
  return `Changed last by ${who ? nameOf(who) : "someone"}${who && isAgent(who) ? " (agent)" : ""}, ${ago(Date.parse(page.at), now)}`;
}

/** Where a place can go: the first places of the space, the handbook, and out of all of them. Never where it is already, nor
 * into itself. */
export function targetsFor(key: string, first: readonly { key: string; name: string }[]): { key: string; name: string }[] {
  const at = key.includes("/") ? key.slice(0, key.lastIndexOf("/")) : "";
  const all = [...(at ? [{ key: "", name: "Spaces, on its own" }] : []), ...first];
  return all.filter((one) => one.key !== at && one.key !== key && !one.key.startsWith(`${key}/`) && one.key !== "agents" && one.key !== "people");
}

/** The address that it gets there. A second page of one name gets a number. */
export const addressIn = (to: string, key: string, turn: number): string => (to && `${to}/`) + key.slice(key.lastIndexOf("/") + 1) + (turn > 1 ? `-${turn}` : "");

/** So many pages of one name in one place are enough. */
const TRIES = 20;

/** Puts a place below another one, with a number behind its name if that is taken. Gives where it is, and what the server said. */
export async function putInto<Got>(key: string, to: string, put: (goal: string) => Promise<Got>): Promise<{ goal: string; got: Got }> {
  for (let turn = 1; ; turn++) {
    const goal = addressIn(to, key, turn);
    try {
      return { goal, got: await put(goal) };
    } catch (why) {
      if (!(why instanceof Refusal) || why.code !== "exists" || turn === TRIES) throw why;
    }
  }
}

/** What a person hears after a move. Nothing breaks by it, but what agents may do with the pages can change, and then it
 * says so. */
export function movedSays(name: string, { needs_yes, tasks = [], mandates_new = [], mandates_gone = [], stayed = [] }: MovedPlace): string {
  const named = (keys: readonly string[]) => (keys.length === 1 ? `The mandate ${mandateName(keys[0]!)}` : `${keys.length} mandates`);
  const all = [
    `${name} is moved. All links still work.`,
    needs_yes.length > 0 && `${many(needs_yes.length, "page")} there ${needs_yes.length === 1 ? "needs" : "need"} a new yes.`,
    mandates_new.length > 0 && `${named(mandates_new)} now ${mandates_new.length === 1 ? "works" : "work"} there too.`,
    mandates_gone.length > 0 && `${named(mandates_gone)} no longer ${mandates_gone.length === 1 ? "covers" : "cover"} it.`,
    tasks.length > 0 && `${many(tasks.length, "open task")} still ${tasks.length === 1 ? "names" : "name"} the old place.`,
    stayed.length > 0 && `${many(stayed.length, "new page")} came meanwhile and stayed in the old place.`,
  ];
  return all.filter(Boolean).join(" ");
}
