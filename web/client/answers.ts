import { later as soon, waitAfter, type Later } from "./later.ts";
import type { Answer, Commit } from "./shapes.ts";
import { Watchers } from "./watchers.ts";

/** Asks the server. The answer may stand at an earlier commit than `least`, if the server has not come so far. */
export type Ask = (question: string, least: Commit) => Promise<Answer<unknown>>;

export type Told = {
  /** `asking` means that a newer answer is on its way. The last one stands here meanwhile. */
  state: "fresh" | "asking" | "failed";
  answer?: Answer<unknown>;
  why?: unknown;
};

type Kept = { answer?: Answer<unknown>; isAsking: boolean; tries: number; why?: unknown };

/** The answers to questions such as a list, Today or a search. Those in sight stay up to date. */
export class Answers {
  #kept = new Map<string, Kept>();
  #watchers = new Watchers();
  /** Every answer from before this is old. */
  #least: Commit = 0;
  /** Nothing is asked again for somebody who may no longer see it. */
  #age = 0;
  readonly #ask: Ask;
  readonly #later: Later;

  constructor(ask: Ask, later: Later = soon) {
    this.#ask = ask;
    this.#later = later;
  }

  read(question: string): Told {
    const kept = this.#kept.get(question);
    if (!kept) return { state: "asking" };
    const answer = kept.answer && { answer: kept.answer };
    if (this.#isFresh(kept)) return { state: "fresh", ...answer };
    return kept.why === undefined ? { state: "asking", ...answer } : { state: "failed", why: kept.why, ...answer };
  }

  /** Keeps this answer up to date until the function that comes back is called. */
  watch(question: string, tell: () => void): () => void {
    const end = this.#watchers.add(question, tell);
    this.#start(question);
    return end;
  }

  /** The space stands at this commit now: by news, or by a change of one's own. */
  changed(at: Commit): void {
    if (at <= this.#least) return;
    this.#least = at;
    for (const question of [...this.#kept.keys()]) {
      if (!this.#watchers.has(question)) this.#kept.delete(question);
    }
    for (const question of this.#watchers.names()) {
      this.#start(question);
      this.#watchers.tell(question);
    }
  }

  forget(): void {
    this.#age++;
    this.#least = 0;
    this.#kept.clear();
    for (const question of this.#watchers.names()) this.#watchers.tell(question);
  }

  #isFresh({ answer }: Kept): boolean {
    return !!answer && answer.at >= this.#least;
  }

  /** At most one is on its way for each question. */
  #start(question: string): void {
    const kept = this.#kept.get(question) ?? { isAsking: false, tries: 0 };
    this.#kept.set(question, kept);
    if (kept.isAsking || this.#isFresh(kept)) return;
    kept.isAsking = true;
    const age = this.#age;
    const done = (take: () => void) => {
      kept.isAsking = false;
      take();
      const isFresh = this.#isFresh(kept);
      kept.tries = isFresh ? 0 : kept.tries + 1;
      this.#watchers.tell(question);
      if (isFresh || !this.#watchers.has(question)) return;
      this.#later(waitAfter(kept.tries), () => {
        if (age === this.#age && this.#watchers.has(question)) this.#start(question);
      });
    };
    this.#ask(question, this.#least).then(
      (answer) =>
        done(() => {
          delete kept.why;
          if (!kept.answer || answer.at >= kept.answer.at) kept.answer = answer;
        }),
      (why: unknown) => done(() => void (kept.why = why ?? "no answer")),
    );
  }
}
