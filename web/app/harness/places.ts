import { LOOKS } from "../looks.ts";

/** What one reads about an agent on its own page. */
export const TABS = [
  { id: "overview", name: "Overview" },
  { id: "inbox", name: "Inbox" },
  { id: "outbox", name: "Outbox" },
  { id: "tasks", name: "Tasks" },
  { id: "journal", name: "Journal" },
  { id: "settings", name: "Settings" },
] as const;
export type TabId = (typeof TABS)[number]["id"];

/** Its own pages that come out of its folder. A skill also has its name in the address. */
export const PAGES = { handbook: { name: "Handbook", look: LOOKS.handbook }, skill: { name: "Skill", look: LOOKS.skills }, learned: { name: "What I learned", look: LOOKS.knowledge } } as const;
export type PageId = keyof typeof PAGES;

/** Where the parts of 0.3.0 stand now. Somebody can have kept their address. */
const BEFORE: Readonly<Record<string, TabId | PageId>> = { space: "overview", drafts: "tasks", skills: "handbook", knowledge: "learned", starts: "settings", rights: "settings" };

/** What an address shows of an agent. */
export function shownAt(query: URLSearchParams): TabId | PageId {
  const at = query.get("at") ?? "";
  if (at === "skills" && query.has("skill")) return "skill";
  if (Object.hasOwn(PAGES, at)) return at as PageId;
  return TABS.find(({ id }) => id === at)?.id ?? (Object.hasOwn(BEFORE, at) ? BEFORE[at]! : "overview");
}
export const isItsPage = (at: TabId | PageId): at is PageId => Object.hasOwn(PAGES, at);

export const placeAddress = (agent: string, at: TabId | PageId, more: Readonly<Record<string, string>> = {}): string => (at === "overview" ? `/${agent}` : `/${agent}?${new URLSearchParams({ at, ...more })}`);
export const skillAddress = (agent: string, skill: string): string => placeAddress(agent, "skill", { skill });
