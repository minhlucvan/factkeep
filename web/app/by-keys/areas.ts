import { stepTo } from "./step.ts";

export type Area = "side" | "page" | "list" | "open";

const isSeen = (one: Element): boolean => one.checkVisibility({ visibilityProperty: true });
const page = () => document.getElementById("scroll");
const at = () => document.activeElement;

/** What of a row has the keyboard: its link, or its first button. */
function entryOf(row: Element): HTMLElement | null {
  if (row instanceof HTMLElement && row.matches("a, button")) return row;
  return row.querySelector<HTMLElement>("a[href]") ?? row.querySelector<HTMLElement>("button:not(:disabled)");
}

/** The entries of all lists of the page, from top to bottom. */
export function entries(): HTMLElement[] {
  const lists = [...(page()?.querySelectorAll("[data-list]") ?? [])];
  return lists.flatMap((list) => [...list.children].flatMap((row) => entryOf(row) ?? [])).filter(isSeen);
}
const links = (): HTMLElement[] => [...document.querySelectorAll<HTMLElement>("#side a[href]")].filter(isSeen);
/** What stands beside a list, or is the one that waits. */
const open = (): HTMLElement | null => document.querySelector<HTMLElement>("#beside, #pan, #scroll [data-open]");
/** A page with words of its own is an area, and its lists come after it. */
const hasText = (): boolean => page()?.querySelector("#doc, [role=document]") != null;

export function areaNow(): Area {
  const one = at();
  if (one?.closest("#side")) return "side";
  if (one?.closest("#beside, #pan, [data-open]")) return "open";
  if (one?.closest("[data-list]")) return "list";
  return hasText() || !entries().length ? "page" : "list";
}

function areas(): Area[] {
  const all: [Area, boolean][] = [
    ["side", links().length > 0],
    ["page", hasText() || !entries().length],
    ["list", entries().length > 0],
    ["open", open() !== null],
  ];
  return all.filter(([, isThere]) => isThere).map(([area]) => area);
}

const isCalm = (): boolean => matchMedia("(prefers-reduced-motion: reduce)").matches;
/** A short push says that it goes no further. */
export function bump(by: 1 | -1, isAcross = false): void {
  const one = at()?.closest<HTMLElement>("li, tr, a, button, #scroll");
  const to = isAcross ? `${by * 5}px 0` : `0 ${by * 5}px`;
  if (one && !isCalm()) one.animate([{ translate: "0 0" }, { translate: to }, { translate: "0 0" }], 140);
}

/** The ground of an entry comes from the one before it. */
function glide(from: Element | null, to: HTMLElement): void {
  const rows = [from, to].map((one) => one?.closest("li"));
  const [was, now] = rows;
  if (!was || !now || was === now || isCalm()) return;
  const way = was.getBoundingClientRect().top - now.getBoundingClientRect().top;
  if (Math.abs(way) < 200) now.animate([{ translate: `0 ${way}px` }, { translate: "0 0" }], { duration: 90, easing: "cubic-bezier(.2,.8,.3,1)", pseudoElement: "::before" });
}

export function toEntry(one: HTMLElement): void {
  const before = at();
  one.focus({ preventScroll: true });
  (one.closest("li, tr") ?? one).scrollIntoView({ block: "nearest" });
  glide(before, one);
}

/** Goes to the next entry or the one before, or moves the page where there is none. `last` is the entry that had the keyboard
 * before. Gives false if the browser does this better. */
export function step(by: 1 | -1, key: string | undefined, last: HTMLElement | undefined): boolean {
  const area = areaNow();
  if (area === "side" || area === "list") {
    const all = area === "side" ? links() : entries();
    const own = all.findIndex((one) => one === at() || one.closest("li, tr")?.contains(at()));
    if (own < 0 && last && all.includes(last)) return toEntry(last), true;
    const to = stepTo(all.length, own, by);
    if (to === undefined) bump(by);
    else toEntry(all[to]!);
    return true;
  }
  // The arrows of the browser move what has the keyboard, if something has it.
  if (key?.startsWith("Arrow") && at() !== document.body) return false;
  const box = area === "open" ? open() : page();
  box?.scrollBy({ top: by * 70 });
  return true;
}

/** Puts the keyboard into an area. */
export function toArea(area: Area, last?: HTMLElement): void {
  if (area === "page") return page()?.focus({ preventScroll: true });
  if (area === "open") {
    const one = open();
    return (one?.querySelector<HTMLElement>("h1[tabindex]") ?? one)?.focus({ preventScroll: true });
  }
  const all = area === "side" ? links() : entries();
  const one = (last && all.includes(last) ? last : undefined) ?? all.find((one) => one.matches("[aria-current]")) ?? all[0];
  if (one) toEntry(one);
}

export function across(by: 1 | -1, last: HTMLElement | undefined): void {
  const all = areas();
  const to = all[all.indexOf(areaNow()) + by];
  if (to) toArea(to, last);
  else bump(by, true);
}
