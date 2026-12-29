import type { Held, Page, PlaceIn, Reviewed } from "../../client/shapes.ts";
import { staysAsItIs } from "../below.tsx";

/** How a page stands, for the one line above its text. */
export type Stands = "look again" | "approved" | "accepted" | "own" | "refused" | "waits" | "nothing";

export function standsNow(page: Page, review: Reviewed | undefined): Stands {
  const { approved, version, newest, trashed } = page;
  if (version !== newest || trashed) return "nothing";
  if (approved?.look) return "look again";
  if (approved?.version === version) return "approved";
  if (page.standing === "accepted" && page.accepted) return "accepted";
  if (!review) return "nothing";
  if (approved?.own) return "own";
  if (page.standing === "refused") return "refused";
  return page.waits ? "waits" : "nothing";
}

/** One thing that is not as it was approved. */
export type Differs = { of: string | null; key: string; name?: string; was?: Held; now?: Held; rests?: true } | { name: string; was: Held; now: Held } | { text: boolean };

/** Each of them once. Nobody may think that nothing changed, so `text: false` says that nobody can tell what.
 * `called` has the titles of pages. */
export function sinceYes({ approved, values = [], moved = [] }: Page, called: Readonly<Record<string, string>> = {}): Differs[] {
  const all = new Map<string, Differs>();
  const add = (one: Differs) => all.set(JSON.stringify(one), one);
  for (const { key, title, name, was, now } of values) add({ of: title ?? called[key] ?? null, key, ...(name !== null && { name }), ...(now !== null && { was, now }) });
  for (const { key } of moved) if (!values.some((one) => one.key === key)) add({ of: called[key] ?? null, key, rests: true });
  for (const { name, was, now } of approved?.fields ?? []) add({ name, was, now });
  if (approved?.words) add({ text: true });
  return all.size ? [...all.values()] : [{ text: false }];
}

/** Whether this person wrote every version after this one. What others wrote while the page was open, they may not have read. */
export const isRead = ({ history }: Page, last: number, me: string): boolean => history.every(({ version, by }) => version <= last || (by.person === me && !by.agent));

/** Agents work by these only as somebody said yes to them. */
const isRule = (key: string): boolean => /^(agents|handbook|policies|skills)(\/|$)/.test(key);
/** What one can do about a yes that nobody asks for. It stands in "···", so that the page itself asks for nothing. */
export function menuOfYes(page: Page, review: Reviewed | undefined, decides: boolean, me: string): { id: "yes" | "no"; name: string; says: string; sign: "close" | "check"; isLeading: true }[] {
  if (!decides || !review || review.unreadable) return [];
  const isMine = page.approved?.by === me;
  const stands = standsNow(page, review);
  if (stands === "approved") return [{ id: "no", name: isMine ? "Take back my yes" : "Take back the yes", says: isRule(page.key) ? "Agents stop working by it" : "The page says so to everybody", sign: "close", isLeading: true }];
  if (stands === "nothing" || stands === "refused" || stands === "accepted") return [{ id: "yes", name: "Say yes to this page", says: "People and agents can rely on it", sign: "check", isLeading: true }];
  return [];
}

/** Whether this person can say yes now: only to the version whose words stand on the screen, and that they read. If something
 * moved below it, the yes says of that too that the page is still right. */
export const mayApprove = (page: Page, review: Reviewed, onScreen: number, isRead: boolean): boolean =>
  page.may_approve === true && !page.closed && isRead && review.version === page.version && onScreen === page.version && !review.unchecked && !review.gone && !review.unreadable && (!review.moved.length || staysAsItIs(page));

/** What a person had in front of them: this version, with what moved under it. */
export type Seen = { version: number; moved: string };
export const seenOf = ({ version, moved = [] }: Page): Seen => ({ version, moved: JSON.stringify(moved) });
/** Whether all of the page is as they saw it, but for what they wrote themself. */
export const hasSeen = (page: Page, seen: Seen, me: string): boolean => isRead(page, seen.version, me) && seenOf(page).moved === seen.moved;

/** So much of the text stands on each side of what a comment is about. */
const AROUND = 32;

/** Where these words stand in what is stored, with a little around them, so that they can be told from equal words
 * elsewhere. `before` is what stands before them on the screen. Without one clear place, the comment is about all of it. */
export function passageOf(blocks: readonly { text?: string; change?: string }[], quote: string, before: string): PlaceIn | undefined {
  if (!quote) return undefined;
  const places = blocks.flatMap(({ text, change }) => {
    if (!text || change === "gone") return [];
    const found: { text: string; at: number }[] = [];
    for (let at = text.indexOf(quote); at >= 0; at = text.indexOf(quote, at + 1)) found.push({ text, at });
    return found;
  });
  const near = before ? places.filter(({ text, at }) => text.slice(0, at).endsWith(before)) : [];
  const [one, ...others] = near.length ? near : places;
  if (!one || others.length) return undefined;
  const { text, at } = one;
  const end = at + quote.length;
  return { passage: { quote, before: text.slice(whole(text, Math.max(0, at - AROUND)), at), after: text.slice(end, whole(text, Math.min(text.length, end + AROUND))) } };
}

/** Some signs are two letters long, and nobody can read half of one. */
const whole = (text: string, at: number): number => (at > 0 && at < text.length && (text.charCodeAt(at) & 0xfc00) === 0xdc00 ? at - 1 : at);

/** What the server writes for agents if a no has its reasons in comments. People read those right below, and no address. */
const FOR_AGENTS = /^Refused\. The open comments below `[^`]*` say what is wrong\.$/;
export const wordsOf = ({ act, words }: NonNullable<Reviewed["decision"]>): string | undefined => (act === "refuse" && FOR_AGENTS.test(words) ? undefined : words || undefined);
