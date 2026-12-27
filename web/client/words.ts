import { Watchers } from "./watchers.ts";

/** What a person typed and did not send, by page and box. Only in this tab, and gone when it closes. */
export class Words {
  #all = new Map<string, string>();
  #watchers = new Watchers();

  at(id: string, box: string): string {
    return this.#all.get(name(id, box)) ?? "";
  }

  type(id: string, box: string, words: string): void {
    if (words) this.#all.set(name(id, box), words);
    else this.#all.delete(name(id, box));
    this.#watchers.tell(name(id, box));
  }

  /** Whether the browser has to ask before this tab closes. Spaces alone are no words. */
  get isEmpty(): boolean {
    return ![...this.#all.values()].some((words) => words.trim());
  }

  watch(id: string, box: string, tell: () => void): () => void {
    return this.#watchers.add(name(id, box), tell);
  }

  forget(): void {
    this.#all.clear();
    for (const one of this.#watchers.names()) this.#watchers.tell(one);
  }
}

const name = (id: string, box: string): string => JSON.stringify([id, box]);
