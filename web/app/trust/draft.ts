import type { MandateInWords, MandateSays } from "../../client/shapes.ts";
import { changed, isMoves, readTerm, type TermChange, termsOf } from "./terms.ts";

/** What somebody typed on the page of a mandate and did not save. It belongs to the version that they had before them, also
 * when another one stands there by now. */
export type Draft = { from: MandateInWords; typed: Readonly<Record<string, string>>; words?: string; title?: string };
/** The same beside the version that stands there now. */
export type Drafted = {
  /** Another version came, or a person decided about the one they had. They look at it before anything goes on. */
  isMoved: boolean;
  changes: Readonly<Record<string, TermChange>>;
  /** Limits that this version does not have any more, as they were typed. */
  lost: readonly { name: string; words: string }[];
  title?: string;
  words?: string;
  open: number;
};

const movesIn = (says: MandateSays | undefined): number[] => (says?.check ?? []).flatMap((check, at) => (isMoves(check) ? at : []));

/** Where a line of one version stands in another. A check has no name, so it goes by its place among the same ones, and only
 * where there are as many of them. */
function placeIn(id: string, was: MandateSays, now: MandateSays): string | undefined {
  if (!id.startsWith("check-")) return id;
  const [before, after] = [movesIn(was), movesIn(now)];
  const at = after[before.indexOf(Number(id.slice("check-".length)))];
  return at === undefined || before.length !== after.length ? undefined : `check-${at}`;
}

const wordsOf = (says: MandateSays, id: string): string | undefined => termsOf(says).find((term) => term.id === id)?.words;

/** Each limit that was typed, at its line in this version. */
function typedOn({ from, typed }: Draft, says: MandateSays | undefined) {
  const [there, lost]: [{ id: string; typed: string; change: TermChange }[], { name: string; words: string }[]] = [[], []];
  for (const [id, words] of Object.entries(typed)) {
    if (!from.says) continue;
    const place = says && placeIn(id, from.says, says);
    try {
      if (!place) throw new Error("It has no such line.");
      const change = readTerm(says, place, words);
      if (wordsOf(changed(says, { [place]: change }), place) !== wordsOf(says, place)) there.push({ id: place, typed: words, change });
    } catch {
      const term = termsOf(changed(from.says, { [id]: readTerm(from.says, id, words) })).find((one) => one.id === id);
      if (term) lost.push({ name: term.name, words: term.words });
    }
  }
  return { there, lost };
}

/** What of it is different from the version that stands there. Without one, from the version that they had. */
export function draftOn(draft: Draft, version: MandateInWords | undefined): Drafted {
  const { from, title, words } = draft;
  const now = version ?? from;
  const { there, lost } = typedOn(draft, now.says);
  const isNew = (typed: string | undefined, was: string, is: string): typed is string => typed !== undefined && typed !== was && typed !== is;
  const isNewTitle = isNew(title?.trim(), from.title, now.title);
  const isNewText = isNew(words, from.about?.text ?? "", now.about?.text ?? "");
  return {
    isMoved: version?.version !== from.version,
    changes: Object.fromEntries(there.map(({ id, change }) => [id, change])),
    lost,
    ...(isNewTitle && { title: title?.trim() ?? "" }),
    ...(isNewText && { words }),
    open: there.length + lost.length + (isNewTitle ? 1 : 0) + (isNewText ? 1 : 0),
  };
}

/** The same on this version, after they looked at it. What has no line there any more is left out. */
export function goOn(draft: Draft, version: MandateInWords): Draft | undefined {
  const { title, words } = draftOn(draft, version);
  const { there } = typedOn(draft, version.says);
  if (!there.length && title === undefined && words === undefined) return undefined;
  return { from: version, typed: Object.fromEntries(there.map(({ id, typed }) => [id, typed])), ...(title !== undefined && { title }), ...(words !== undefined && { words }) };
}
