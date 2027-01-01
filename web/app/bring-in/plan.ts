import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { placesIn } from "../questions.ts";
import { nameFrom, whyOf } from "../words.ts";

/** So large a note may be to come in. */
export const MOST_BYTES = 2 * 1024 * 1024;
/** So many notes one folder may bring in at once. */
export const MOST_NOTES = 500;

const MARKDOWN = /\.(md|markdown)$/i;
const HIDDEN = /(^|\/)\./;
const SKIPPED = /(^|\/)node[-_]?modules(\/|$)/i;
/** Names that may hold a secret or another person's information. A guess, so it warns and never blocks. */
const RISKY =
  /(^|[\/_.-])(password|passwords|passwd|secret|secrets|token|tokens|credential|credentials|api[-_ ]?key|private[-_ ]?key|ssh|id_rsa|wallet|seed[-_ ]?phrase|customer|customers|client|clients|patient|patients|employee|employees|salary|salaries|payroll|invoice|invoices|passport|licen[cs]e|ssn|birthday|birthdays|medical|health|bank|tax)([\/_.-]|$)/i;
/** Scopes that the app gives a meaning of its own, so an imported folder never takes one. */
const RESERVED = new Set([
  "agents",
  "handbook",
  "policies",
  "mandates",
  "types",
  "views",
  "skills",
  "sys",
  "people",
  "journal",
  "tips",
  "trust",
  "tasks",
]);

export type Picked = { path: string; size: number };
export type Note = { path: string; size: number; risky: boolean };
export type Scan = { source: string; notes: Note[]; total: number; leftOut: number; tooMany: number };

/** A relative path with one kind of separator and no `./` in front. */
export const cleanPath = (path: string): string => path.replace(/\\/g, "/").replace(/^\.?\/+/, "");

/** Whether a name looks like it may hold a secret or other people's information. */
export const isRisky = (path: string): boolean => RISKY.test(path);

/** The name of the folder that holds these files, or “Imported notes” when they have no folder in front. */
function sourceOf(paths: readonly string[]): string {
  for (const path of paths) {
    const cut = path.indexOf("/");
    if (cut > 0) return path.slice(0, cut);
  }
  return "Imported notes";
}

/** What a folder holds that can come in. It reads names and sizes only; no note's text is read here. */
export function scanOf(picked: readonly Picked[]): Scan {
  const paths = picked.map(({ path }) => cleanPath(path));
  const source = sourceOf(paths);
  const eligible: Picked[] = [];
  picked.forEach(({ size }, at) => {
    const path = paths[at]!;
    if (!MARKDOWN.test(path) || HIDDEN.test(path) || SKIPPED.test(path) || size > MOST_BYTES) return;
    eligible.push({ path, size });
  });
  const leftOut = picked.length - eligible.length;
  if (eligible.length > MOST_NOTES) return { source, notes: [], total: picked.length, leftOut, tooMany: eligible.length };
  const notes = eligible
    .map(({ path, size }) => ({ path, size, risky: isRisky(path) }))
    .sort((one, other) => one.path.localeCompare(other.path));
  return { source, notes, total: picked.length, leftOut, tooMany: 0 };
}

/** The notes that start ticked: the ones whose names are not marked as possibly private. */
export const startsTicked = (scan: Scan): Set<string> => new Set(scan.notes.filter(({ risky }) => !risky).map(({ path }) => path));

/** A free top-level name from these words, avoiding names already taken and scopes the app uses. */
export function freeTop(source: string, taken: ReadonlySet<string>): string {
  const base = nameFrom(source);
  for (let turn = 1; ; turn++) {
    const name = turn === 1 ? base : `${base}-${turn}`;
    if (!taken.has(name) && !RESERVED.has(name)) return name;
  }
}

/** The name of the new folder below `Pages` for a source, free of what is there and of scopes the app uses. */
export function prefixFor(source: string, existing: readonly string[]): string {
  return freeTop(source, new Set(existing.map((key) => key.split("/")[0] ?? "")));
}

/** The words after the front matter, or all of them when there is none. */
function withoutFrontmatter(text: string): string {
  const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/);
  if (lines[0]?.trim() !== "---") return lines.join("\n");
  for (let at = 1; at < lines.length; at++) {
    if (["---", "..."].includes(lines[at]!.trim())) return lines.slice(at + 1).join("\n");
  }
  return lines.join("\n");
}

/** A note's title: its first `#` heading, or else its file name. */
export function titleOf(path: string, text: string): string {
  for (const line of withoutFrontmatter(text).split(/\r?\n/)) {
    const heading = /^#\s+(.+?)\s*#*\s*$/.exec(line);
    const words = heading?.[1]?.trim().replace(/\s+/g, " ");
    if (words) return words;
  }
  const name = (path.split("/").pop() ?? path).replace(MARKDOWN, "").trim();
  return name || "Untitled";
}

/** The key for one note below the source folder, with its own subfolders kept. */
export function keyOf(prefix: string, path: string): string {
  const parts = cleanPath(path).split("/");
  if (parts.length > 1) parts.shift();
  const last = parts.pop() ?? "note";
  parts.push(last.replace(MARKDOWN, ""));
  return [prefix, ...parts.map((part) => nameFrom(part))].join("/");
}

/** A note's path as a person sees it inside the chosen folder. */
export const withoutSource = (path: string, source: string): string => (path.startsWith(`${source}/`) ? path.slice(source.length + 1) : path);

export type ImportResult = {
  prefix: string;
  source: string;
  pages: { path: string; key: string; title: string }[];
  failed: { path: string; why: string }[];
};

export type ImportAsk = {
  space: Pick<Space, "act">;
  scan: Scan;
  chosen: readonly string[];
  existing: readonly string[];
  read: (path: string) => Promise<string>;
  onProgress?: (done: number, total: number) => void;
};

/** Saves the chosen notes as ordinary pages below a new folder named after the source. No rule, agent or key. */
export async function importNotes({ space, scan, chosen, existing, read, onProgress }: ImportAsk): Promise<ImportResult> {
  const wanted = new Set(chosen);
  const notes = scan.notes.filter(({ path }) => wanted.has(path));
  const prefix = prefixFor(scan.source, existing);
  const used = new Set<string>();
  const pages: ImportResult["pages"] = [];
  const failed: ImportResult["failed"] = [];
  let done = 0;
  for (const note of notes) {
    try {
      const text = await read(note.path);
      const title = titleOf(note.path, text);
      const base = keyOf(prefix, note.path);
      let saved: string | undefined;
      for (let turn = 1; turn <= 20; turn++) {
        const key = turn === 1 ? base : `${base}-${turn}`;
        if (used.has(key)) continue;
        try {
          await space.act("/v1/do/page.save", { key, title, text }, [placesIn(""), placesIn(prefix)]);
          saved = key;
          used.add(key);
          break;
        } catch (why) {
          if (why instanceof Refusal && why.code === "exists") continue;
          throw why;
        }
      }
      if (!saved) throw new Error("there is no free name for this note");
      pages.push({ path: note.path, key: saved, title });
    } catch (why) {
      failed.push({ path: note.path, why: whyOf(why) });
    } finally {
      done += 1;
      onProgress?.(done, notes.length);
    }
  }
  return { prefix, source: scan.source, pages, failed };
}
