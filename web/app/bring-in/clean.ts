import type { SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { SPACES } from "../questions.ts";
import { whyOf } from "../words.ts";
import { cleanPath, freeTop, keyOf, MOST_NOTES, scanOf, titleOf, type Picked } from "./plan.ts";

export type SourceKind = "folder" | "files";
export type CleanSource = { id: string; kind: SourceKind; name: string; files: Picked[] };
export type CleanNote = { id: string; sourceId: string; kind: SourceKind; sourceName: string; path: string; size: number; risky: boolean };
export type SourceScan = { id: string; kind: SourceKind; name: string; notes: CleanNote[]; total: number; leftOut: number; tooMany: number };
export type CleanScan = { sources: SourceScan[]; notes: CleanNote[]; total: number; leftOut: number; tooMany: number };

/** What every source holds that can come in, with the same rules as one folder and one limit across all sources. */
export function scanSources(sources: readonly CleanSource[]): CleanScan {
  const scanned: SourceScan[] = sources.map((source) => {
    const one = scanOf(source.files);
    const notes = one.notes.map((note) => ({
      id: `${source.id}:${note.path}`,
      sourceId: source.id,
      kind: source.kind,
      sourceName: source.name,
      path: note.path,
      size: note.size,
      risky: note.risky,
    }));
    return { id: source.id, kind: source.kind, name: source.name, notes, total: one.total, leftOut: one.leftOut, tooMany: one.tooMany };
  });
  const total = scanned.reduce((sum, one) => sum + one.total, 0);
  const leftOut = scanned.reduce((sum, one) => sum + one.leftOut, 0);
  const offered = scanned.reduce((sum, one) => sum + (one.tooMany || one.notes.length), 0);
  const tooMany = scanned.some((one) => one.tooMany > 0) || offered > MOST_NOTES ? offered : 0;
  return { sources: scanned, notes: tooMany ? [] : scanned.flatMap((one) => one.notes), total, leftOut, tooMany };
}

/** The notes that start ticked. */
export const cleanStartsTicked = (scan: CleanScan): Set<string> => new Set(scan.notes.filter(({ risky }) => !risky).map(({ id }) => id));

/** Keeps what a person chose when a source joins or leaves; newly added safe notes start ticked. */
export function mergeTicked(previous: ReadonlySet<string>, before: CleanScan, after: CleanScan): Set<string> {
  const old = new Set(before.notes.map(({ id }) => id));
  const next = new Set<string>();
  for (const note of after.notes) {
    if (old.has(note.id) ? previous.has(note.id) : !note.risky) next.add(note.id);
  }
  return next;
}

const stemOf = (path: string): string => {
  const name = (cleanPath(path).split("/").pop() ?? path).replace(/\.(md|markdown)$/i, "").trim();
  return name || "note";
};

export type CleanSaver = { act: (path: string, body: unknown) => Promise<unknown> };
export type CleanResult = {
  pages: { sourceId: string; kind: SourceKind; sourceName: string; path: string; key: string; title: string }[];
  failed: { sourceId: string; sourceName: string; path: string; why: string }[];
  prefixes: Record<string, string>;
};

export type CleanAsk = {
  act: CleanSaver["act"];
  scan: CleanScan;
  chosen: readonly string[];
  read: (note: CleanNote) => Promise<string>;
  onProgress?: (done: number, total: number) => void;
};

/** Copies the chosen notes into a space: folder sources become folders, loose files stand at the top. */
export async function importClean({ act, scan, chosen, read, onProgress }: CleanAsk): Promise<CleanResult> {
  const wanted = new Set(chosen);
  const notes = scan.notes.filter(({ id }) => wanted.has(id));
  const taken = new Set<string>();
  const prefixes = new Map<string, string>();
  for (const note of notes) {
    if (note.kind !== "folder" || prefixes.has(note.sourceId)) continue;
    const source = scan.sources.find(({ id }) => id === note.sourceId);
    const prefix = freeTop(source?.name ?? note.sourceName, taken);
    taken.add(prefix);
    prefixes.set(note.sourceId, prefix);
  }
  const used = new Set<string>();
  const pages: CleanResult["pages"] = [];
  const failed: CleanResult["failed"] = [];
  let done = 0;
  for (const note of notes) {
    try {
      const text = await read(note);
      const title = titleOf(note.path, text);
      let base: string;
      if (note.kind === "folder") {
        const prefix = prefixes.get(note.sourceId);
        if (!prefix) throw new Error("the source folder has no name");
        base = keyOf(prefix, note.path);
      } else {
        base = freeTop(stemOf(note.path), taken);
        taken.add(base);
      }
      let saved: string | undefined;
      for (let turn = 1; turn <= 20; turn++) {
        const key = turn === 1 ? base : `${base}-${turn}`;
        if (used.has(key)) continue;
        try {
          await act("/v1/do/page.save", { key, title, text });
          saved = key;
          used.add(key);
          break;
        } catch (why) {
          if (why instanceof Refusal && why.code === "exists") continue;
          throw why;
        }
      }
      if (!saved) throw new Error("there is no free name for this note");
      pages.push({ sourceId: note.sourceId, kind: note.kind, sourceName: note.sourceName, path: note.path, key: saved, title });
    } catch (why) {
      failed.push({ sourceId: note.sourceId, sourceName: note.sourceName, path: note.path, why: whyOf(why) });
    } finally {
      done += 1;
      onProgress?.(done, notes.length);
    }
  }
  return { pages, failed, prefixes: Object.fromEntries(prefixes) };
}

export type CleanOutcome = { made: SpaceMade; result: CleanResult };
export type CleanCreateAsk = {
  space: Pick<Space, "act">;
  name: string;
  scan: CleanScan;
  chosen: readonly string[];
  read: (note: CleanNote) => Promise<string>;
  open: (address: string) => CleanSaver;
  onProgress?: (done: number, total: number) => void;
};

/** Makes the new space, then copies through a saver pointed at that space. The one-time key is not kept for the page. */
export async function createCleanSpaceAndCopy({ space, name, scan, chosen, read, open, onProgress }: CleanCreateAsk): Promise<CleanOutcome> {
  const made = await space.act<SpaceMade>("/v1/spaces", { name: name.trim() }, [SPACES]);
  const result = await importClean({ act: open(made.address).act, scan, chosen, read, onProgress });
  return { made, result };
}
