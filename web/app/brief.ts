import type { BriefPage, BriefShown } from "../client/shapes.ts";
import { nameFrom, nameOf } from "./words.ts";

/** So many pages one brief can have. */
export const MOST = 30;

/** What a person changed in the pages that an agent suggests: those they do not want, other titles, and their own. */
export type Changes = { off: string[]; titles: Record<string, string>; added: string[] };
export const NONE: Changes = { off: [], titles: {}, added: [] };

/** They are kept with the words that nobody sent yet, so they are there when the window opens again. */
export function changesIn(words: string): Changes {
  try {
    return { ...NONE, ...(JSON.parse(words) as Partial<Changes>) };
  } catch {
    return NONE;
  }
}

/** Whether it waits for the agent or for the person who asked. */
export const isStill = ({ is }: Pick<BriefShown, "is">): boolean => is === "asked" || is === "thinks" || is === "suggested";

/** The first of these names that nobody has. */
function free(name: string, taken: (key: string) => boolean): string {
  for (let turn = 1; ; turn++) {
    const one = turn === 1 ? name : `${name}-${turn}`;
    if (!taken(one)) return one;
  }
}

/** Who looks at it, as long as nobody does too. */
export const agentOf = ({ for: who }: Pick<BriefShown, "for">): string => (who ? nameOf(who) : "An agent");

/** What a brief asks for. Without a place the server finds a free one beside the first places, and names it in its answer. */
export const questionOf = (text: string, who: string | null | undefined, below: string): { text: string; for?: string; place?: string } => ({ text, ...(who && { for: who }), ...(below && { place: below }) });

/** The agent that the words begin with, such as `@penna`. The team decides if there is none, and `null` is a name that no
 * agent has. */
export function namedIn(text: string, agents: readonly string[]): string | null | undefined {
  const name = /^\s*@([\w-]+)/.exec(text)?.[1]?.toLowerCase();
  return name === undefined ? undefined : (agents.find((one) => one.toLowerCase() === `agents/${name}`) ?? null);
}

/** The words without the name at their beginning, which a brief has in a field of its own. */
export const withoutName = (text: string): string => text.replace(/^\s*@[\w-]+[\s,:]*/, "").trim();

/** Where a brief goes, as a person chooses it: a place that the server found has no page yet, so it stands on its own. */
export const homeOf = (place: string, places: readonly { key: string }[]): string => (place.includes("/") || places.some(({ key }) => key === place) ? place : "");

/** The page that holds all the others, if there is one. */
const topOf = ({ pages }: Pick<BriefShown, "pages">): string | undefined => (pages.length > 1 ? pages.find(({ key }) => pages.every((one) => one.key === key || one.key.startsWith(`${key}/`)))?.key : undefined);

export type Row = { key: string; title: string; about: string; isTop: boolean; isOn: boolean; mayGo: boolean };
/** The pages of the agent as the window shows them. The one above the others has to stay, and so has the last one. */
export function rowsOf(brief: BriefShown, { off, titles, added }: Changes): Row[] {
  const top = topOf(brief);
  const isOn = (key: string) => key === top || !off.includes(key);
  const count = brief.pages.filter(({ key }) => isOn(key)).length + added.length;
  return brief.pages.map(({ key, title, about = "" }) => ({ key, title: titles[key] ?? title, about, isTop: key === top, isOn: isOn(key), mayGo: key !== top && (!isOn(key) || count > 1) }));
}

/** What the agent is asked to write. A title without words is the one of the agent. */
export function pagesOf(brief: BriefShown, changes: Changes): BriefPage[] {
  const all = brief.pages.map(({ about = "", ...one }) => ({ ...one, title: changes.titles[one.key]?.trim() || one.title, about }));
  const wanted = new Set(rowsOf(brief, changes).filter(({ isOn }) => isOn).map(({ key }) => key));
  const keys = new Set(all.map(({ key }) => key));
  const below = topOf(brief) ?? brief.place;
  const own = changes.added.map((title) => title.trim()).filter(Boolean).map((title) => {
    const key = free(`${below}/${nameFrom(title)}`, (one) => keys.has(one));
    keys.add(key);
    return { key, title, about: "" };
  });
  return [...all.filter(({ key }) => wanted.has(key)), ...own];
}
