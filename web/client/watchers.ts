/** Who wants to know when something changes, by name. */
export class Watchers {
  #all = new Map<string, Set<() => void>>();

  /** Gives back what ends it. */
  add(name: string, tell: () => void): () => void {
    const those = this.#all.get(name) ?? new Set();
    // The same function may be given twice, and each ends by itself.
    const mine = () => tell();
    this.#all.set(name, those.add(mine));
    return () => {
      those.delete(mine);
      if (those.size === 0 && this.#all.get(name) === those) this.#all.delete(name);
    };
  }

  has(name: string): boolean {
    return this.#all.has(name);
  }

  names(): string[] {
    return [...this.#all.keys()];
  }

  tell(name: string): void {
    for (const tell of [...(this.#all.get(name) ?? [])]) tell();
  }
}
