import type { JournalEntry } from "../../client/shapes.ts";
import type { Words } from "../journal/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { large, namesIn, nameOf, parents, placeName } from "../words.ts";

export type Made = { key: string; name: string; to: string; where: string; at: string };

const DRAFTS = "sys/drafts/";

/** The pages that an agent wrote, from its acts, the newest first. Each stands there once. */
export function madeIn(entries: readonly JournalEntry[]): Made[] {
  const all = new Map<string, Made>();
  for (const { act, at, called = {}, folder, judged, pages = [], task, title, trashed } of entries) {
    // What it learned, what came from a folder outside and what it judged is nothing that it made.
    if (act !== "did" || folder || judged || trashed) continue;
    const name = namesIn(pages.map(({ key }) => ({ key, page: called[key] === undefined ? null : { title: called[key] }, written: null })));
    for (const { key } of pages) {
      if (all.has(key)) continue;
      const isDraft = key.startsWith(DRAFTS);
      if (key.startsWith("sys/") && !isDraft) continue;
      const above = parents(key).at(-1);
      const where = isDraft ? (task ? `handed in for ${title}` : "handed in") : above ? `in ${placeName(above)}` : "";
      // Whoever wrote one page is told its title by the act itself.
      const own = pages.length === 1 && !task ? title : name(key);
      all.set(key, { key, name: isDraft && called[key] === undefined ? "A draft" : own, to: pageAddress(key), where, at });
    }
  }
  return [...all.values()];
}

/** An act on the page of the one who did it: nobody has to read there who it was. */
export function withoutWho([first = "", ...rest]: Words, agent: string): Words {
  const who = `${nameOf(agent)} `;
  return typeof first === "string" && first.startsWith(who) ? [large(first.slice(who.length)), ...rest] : [first, ...rest];
}
