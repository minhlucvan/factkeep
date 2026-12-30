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

type Kept = {
  answer?: Answer<unknown>;
  isAsking: boolean;
  tries: number;
  why?: unknown;
  /** How often it was asked `again`, and at which of these the answer was asked for. */
  turn: number;
  answerTurn: number;
};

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

  /** Keeps this answer up to date until the function that comes back is called. `drawnWith` is the answer
   * that whoever watches has seen. If another one came before they watched, it is told at once, because nobody would
   * tell them again. */
  watch(question: string, tell: () => void, drawnWith?: { answer: Answer<unknown> | undefined }): () => void {
    const end = this.#watchers.add(question, tell);
    this.#start(question);
    if (drawnWith && this.#kept.get(question)?.answer !== drawnWith.answer) tell();
    return end;
  }

  /** Asks for what somebody will probably look at next. If nobody does, the next change drops it. */
  ahead(question: string): void {
    this.#start(question);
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

  /** Who is in a space, what someone keeps at the side or a login are no commits. Whoever changes them says so here. */
  again(question: string): void {
    const kept = this.#kept.get(question);
    if (!kept) return;
    if (!this.#watchers.has(question)) return void this.#kept.delete(question);
    kept.turn++;
    this.#start(question);
    this.#watchers.tell(question);
  }

  /** The server was put back to this commit. What was read before may never have been. */
  afresh(at: Commit): void {
    this.forget();
    this.#least = at;
    for (const question of this.#watchers.names()) this.#start(question);
  }

  /** The server started again, or the news begin anew. Everything in sight is asked again, and until the answers are here
   * the last ones stay: whoever writes in a page must not lose it. */
  renew(at: Commit): void {
    this.#least = Math.max(this.#least, at);
    for (const question of [...this.#kept.keys()]) this.again(question);
  }

  forget(): void {
    this.#age++;
    this.#least = 0;
    this.#kept.clear();
    for (const question of this.#watchers.names()) this.#watchers.tell(question);
  }

  #isFresh({ answer, turn, answerTurn }: Kept): boolean {
    return !!answer && answer.at >= this.#least && turn === answerTurn;
  }

  /** At most one is on its way for each question. */
  #start(question: string): void {
    const kept = this.#kept.get(question) ?? { isAsking: false, tries: 0, turn: 0, answerTurn: 0 };
    this.#kept.set(question, kept);
    if (kept.isAsking || this.#isFresh(kept)) return;
    kept.isAsking = true;
    const age = this.#age;
    const { turn } = kept;
    const done = (take: () => void) => {
      kept.isAsking = false;
      take();
      const isFresh = this.#isFresh(kept);
      kept.tries = isFresh ? 0 : kept.tries + 1;
      this.#watchers.tell(question);
      // Nobody saw it fail, so whoever opens it next begins with nothing.
      if (kept.why !== undefined && !this.#watchers.has(question) && this.#kept.get(question) === kept) return void this.#kept.delete(question);
      if (isFresh || age !== this.#age || !this.#watchers.has(question)) return;
      if (turn !== kept.turn) return this.#start(question);
      this.#later(waitAfter(kept.tries), () => {
        if (age === this.#age && this.#watchers.has(question)) this.#start(question);
      });
    };
    this.#ask(question, this.#least).then(
      (answer) =>
        done(() => {
          delete kept.why;
          if (kept.answer && answer.at < kept.answer.at) return;
          kept.answer = answer;
          kept.answerTurn = turn;
        }),
      (why: unknown) => done(() => void (kept.why = why ?? "no answer")),
    );
  }
}
