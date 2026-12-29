import { isSign, type SignName } from "../../design/signs.tsx";

/** A page that stays at hand. `to` is its address in the space, and `name` its title as it was seen last. */
export type OpenTab = { to: string; name: string; sign?: SignName };
/** The open tabs, which of them is read, and the pages where this person was, the last one first. */
export type OpenTabs = { all: readonly OpenTab[]; at: number; recent: readonly OpenTab[] };

export const NONE: OpenTabs = { all: [], at: 0, recent: [] };

/** So many pages of before are kept. The one that is read is among them. */
const MOST = 6;

const pathOf = (to: string): string => to.split("?")[0]!;

/** Someone went there. A tab that has the page already comes to the front, and else the way goes on in this one. */
export function visited(now: OpenTabs, to: string): OpenTabs {
  const at = now.all.findIndex((one) => one.to === to);
  if (at >= 0) return at === now.at ? now : { ...now, at };
  if (!now.all.length) return { ...now, all: [{ to, name: "" }], at: 0 };
  return { ...now, all: now.all.map((one, own) => (own === now.at ? { to, name: pathOf(one.to) === pathOf(to) ? one.name : "" } : one)) };
}

/** Another tab, behind the others. The one that is read stays. */
export const added = (now: OpenTabs, to: string, name: string): OpenTabs => (now.all.some((one) => one.to === to) ? now : { ...now, all: [...now.all, { to, name }] });

/** One tab less. `to` is where to go if it was the one that is read. The last one stays. */
export function closed(now: OpenTabs, to: string): { tabs: OpenTabs; to?: string } {
  const gone = now.all.findIndex((one) => one.to === to);
  if (gone < 0 || now.all.length < 2) return { tabs: now };
  const all = now.all.filter((_, own) => own !== gone);
  if (gone !== now.at) return { tabs: { ...now, all, at: now.at - (gone < now.at ? 1 : 0) } };
  const at = Math.min(gone, all.length - 1);
  return { tabs: { ...now, all, at }, to: all[at]!.to };
}

/** What a page is called, as soon as it says so. */
export function named(now: OpenTabs, to: string, name: string, sign?: SignName): OpenTabs {
  const page = { to, name, ...(sign && { sign }) };
  const all = now.all.some((one) => one.to === to && one.name !== name) ? now.all.map((one) => (one.to === to ? page : one)) : now.all;
  const [first] = now.recent;
  const recent = !to.startsWith("/pages/") || (first?.to === to && first.name === name && first.sign === sign) ? now.recent : [page, ...now.recent.filter((one) => pathOf(one.to) !== pathOf(to))].slice(0, MOST);
  return all === now.all && recent === now.recent ? now : { ...now, all, recent };
}

/** Where this person was before the page that is read. A page is one, however it was looked at. */
export const recentPages = ({ all, at, recent }: OpenTabs): readonly OpenTab[] => recent.filter(({ to }, own) => pathOf(to) !== pathOf(all[at]?.to ?? "") && recent.findIndex((one) => pathOf(one.to) === pathOf(to)) === own).slice(0, MOST - 1);

const isList = (all: unknown): all is OpenTab[] => Array.isArray(all) && all.every((one) => typeof one?.to === "string" && /^\/(?!\/)/.test(one.to) && typeof one.name === "string" && (one.sign === undefined || isSign(one.sign)));
/** The tabs as the history of the browser kept them over a reload. */
export function readKept(kept: unknown): OpenTabs {
  const { all, at, recent } = (kept ?? {}) as Partial<OpenTabs>;
  return isList(all) && isList(recent) && typeof at === "number" && all[at] ? { all, at, recent } : NONE;
}
