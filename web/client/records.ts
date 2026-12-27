import type { Commit, Id, Version } from "./shapes.ts";
import { Watchers } from "./watchers.ts";

/** Which version of a page is the newest that we heard of. `version` is missing if the page is gone. */
type Newest = { at: Commit; version?: number };

export type Read<Value> =
  | { state: "fresh"; version: number; value: Value }
  /** A newer version is known and not here yet. `value` is the last one that is here. */
  | { state: "behind"; version: number; value?: Value }
  | { state: "gone" }
  | { state: "unknown" };

/** Every page that this tab knows. A version never changes, and what is newest only moves forward. */
export class Records<Value> {
  #newest = new Map<Id, Newest>();
  /** By page, then by version. The page that was used last stands last. */
  #kept = new Map<Id, Map<number, Value>>();
  #watchers = new Watchers();
  readonly #most: number;

  constructor(most = 200) {
    this.#most = most;
  }

  /** Takes a version that an answer brought. */
  take({ id, version, at, value }: Version<Value>): void {
    const versions = this.#kept.get(id) ?? new Map<number, Value>();
    const isNew = !versions.has(version);
    if (isNew) versions.set(version, value);
    this.#use(id, versions);
    if (this.#move(id, { at, version }) || isNew) this.#watchers.tell(id);
  }

  /** Takes the word that this version is stored, before its text is here. */
  heard(id: Id, version: number, at: Commit): void {
    if (this.#move(id, { at, version })) this.#watchers.tell(id);
  }

  gone(id: Id, at: Commit): void {
    if (this.#move(id, { at })) this.#watchers.tell(id);
  }

  read(id: Id): Read<Value> {
    const newest = this.#newest.get(id);
    if (!newest) return { state: "unknown" };
    const { version } = newest;
    if (version === undefined) return { state: "gone" };
    const versions = this.#kept.get(id);
    if (versions?.has(version)) return { state: "fresh", version, value: versions.get(version) as Value };
    const last = Math.max(...[...(versions?.keys() ?? [])].filter((one) => one < version));
    return last > 0 ? { state: "behind", version, value: versions?.get(last) as Value } : { state: "behind", version };
  }

  /** One version, however old. */
  at(id: Id, version: number): Value | undefined {
    return this.#kept.get(id)?.get(version);
  }

  /** Calls `tell` after each change of this page. Gives back what ends it. */
  watch(id: Id, tell: () => void): () => void {
    return this.#watchers.add(id, tell);
  }

  forget(): void {
    this.#newest.clear();
    this.#kept.clear();
    for (const id of this.#watchers.names()) this.#watchers.tell(id);
  }

  /** Whether it is really newer than what we knew. */
  #move(id: Id, next: Newest): boolean {
    const now = this.#newest.get(id);
    // A page counts its own versions, and that is exact. The commit of an answer may be from before it.
    const both = now?.version !== undefined && next.version !== undefined;
    if (now && (both ? now.version! >= next.version! : now.at >= next.at)) return false;
    this.#newest.set(id, now && now.at > next.at ? { ...next, at: now.at } : next);
    return now?.version !== next.version || !now;
  }

  #use(id: Id, versions: Map<number, Value>): void {
    this.#kept.delete(id);
    this.#kept.set(id, versions);
    // Only the text goes. That a newer version exists is never forgotten, or an old answer could come back.
    for (const old of this.#kept.keys()) {
      if (this.#kept.size <= this.#most) return;
      if (old !== id && !this.#watchers.has(old)) this.#kept.delete(old);
    }
  }
}
