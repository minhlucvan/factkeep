import type { Doc } from "../../client/shapes.ts";

/** What stands beside the text of one version, as much of `GET /api/artifact` as a yes needs in words. */
export type Review = {
  kind: string;
  title_cut: boolean;
  /** What its writer says about it. */
  text?: string;
  terms: { status: string; valid: { from?: string; until?: string } | null; public_at: string | null; due: string | null };
  evidence: readonly { source: string; quote?: string }[];
  sources: Readonly<Record<string, { key: string; version: number; value?: string | null; missing?: boolean; problem?: string | null }>>;
  sources_total: number;
  /** Words of the source that its parts do not show. The server gives 50 of them at most. */
  left_out?: readonly string[];
};

/** One line. Each name stands for itself, so that nobody's words can look like ours. */
export type Covered = { says: string; names?: readonly { name: string; words?: string }[] };

/** The words of the server for a text that nobody marked in another way. */
const ORDINARY = ["proposed", "supported"];
const MOST_LEFT_OUT = 50;
const MOST_WORDS = 60;

const start = (words: string): string => (words.length > MOST_WORDS ? `${words.slice(0, MOST_WORDS)}…` : words);
const day = (at: string): string => at.slice(0, 10);

/** What a yes covers and a reader does not see in the text. An ordinary page has none of it. `links` says which links lead
 * to a page of this space: one press on them shows where. */
export function coversOf(review: Review, doc: Doc | undefined, links: Readonly<Record<string, unknown>>): Covered[] {
  const { terms, evidence, sources } = review;
  const all: Covered[] = [];
  const { led, titles, code } = unseenIn(doc);
  const outside = [...led].filter(([to]) => !Object.hasOwn(links, to));
  if (outside.length) all.push({ says: "Links that lead to", names: outside.map(([name, words]) => named(name, start(words.trim()))) });
  if (titles.size) all.push({ says: "Words that show only when the mouse rests on a link:", names: [...titles].map((name) => ({ name })) });
  if (code.size) all.push({ says: "Words beside its code:", names: [...code].map((name) => ({ name })) });
  if (!doc && review.left_out?.length) all.push({ says: `Words in its source that are not shown: ${review.left_out.join(" ")}${review.left_out.length >= MOST_LEFT_OUT ? " and maybe more" : ""}` });
  if (review.title_cut) all.push({ says: "The title is longer than it is shown." });
  if (review.text) all.push({ says: `What its writer says about it: ${review.text}` });
  if (evidence.length) all.push({ says: "What it was made from:", names: evidence.map(({ source, quote }) => named(source, quote ?? "")) });
  if (review.sources_total > 0) {
    const first = Object.values(sources);
    const isAll = first.length >= review.sources_total;
    const names = first.map(({ key, version, value, missing, problem }) => named(key, [`version ${version}`, missing || problem ? "it cannot be read" : value && start(value)].filter(Boolean).join(", ")));
    all.push({ says: isAll ? "What it rests on:" : `The first ${first.length} of ${review.sources_total} things that it rests on:`, names });
  }
  if (!ORDINARY.includes(terms.status)) all.push({ says: `Its writer marked it as ${terms.status}.` });
  const { from, until } = terms.valid ?? {};
  if (from || until) all.push({ says: `It holds${from ? ` from ${day(from)}` : ""}${until ? ` until ${day(until)}` : ""}.` });
  if (terms.public_at) all.push({ says: `It is public since ${day(terms.public_at)}.` });
  if (terms.due) all.push({ says: `Someone should look at it again by ${day(terms.due)}.` });
  return all;
}

const named = (name: string, words: string) => ({ name, ...(words && { words }) });

/** Where links lead, their titles, and names beside code. */
function unseenIn(doc: Doc | undefined) {
  const [led, titles, code] = [new Map<string, string>(), new Set<string>(), new Set<string>()];
  const walk = ({ type, text, attrs, marks, content }: Doc): void => {
    const words = text ?? String(attrs?.["text"] ?? "");
    for (const { type, attrs } of marks ?? []) {
      if (type !== "link") continue;
      const href = String(attrs?.["href"] ?? "");
      if (href.trim() !== words.trim()) led.set(href, (led.get(href) ?? "") + words);
      if (attrs?.["title"]) titles.add(String(attrs["title"]));
    }
    const language = type === "codeBlock" ? String(attrs?.["language"] ?? "") : "";
    // The name of a language says nothing to a person, and anything else does.
    if (language && !/^[a-z]{1,12}$/.test(language)) code.add(language);
    content?.forEach(walk);
  };
  if (doc) walk(doc);
  return { led, titles, code };
}
