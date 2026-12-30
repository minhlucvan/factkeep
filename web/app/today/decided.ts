import type { Holding } from "../holding.ts";
import type { Choice } from "./going.ts";

export type Undo = { page: string; thread: string } | { gone: string; saw: number } | { key: string; decision: number } | { key: string; version: number };
/** What a person did with one of them. `isOnItsWay`: the server has not taken it yet, and nothing may say that it did. */
export type Done = { choice: Choice; words?: string; undo?: readonly Undo[]; isOnItsWay?: true };
/** `send` gives the way back, if there is one. When the page closes, all of it has to go at once. */
export type Decision = Pick<Done, "choice" | "words"> & { send: (isLeaving: boolean) => Promise<Done["undo"]> };

type About = {
  changed: () => void;
  /** It is off the screen. */
  left: (id: string, choice: Choice) => void;
  /** The server took it. */
  done: (id: string, done: Done, name: string) => void;
  /** It waits again, and the server heard nothing. */
  back: (id: string) => void;
  refused: (id: string, name: string, why: unknown) => void;
  takeBack: (id: string, undo: readonly Undo[]) => Promise<void>;
};

/** What was decided since somebody began to go through what waits, in this order. */
export class Decided {
  #all: ReadonlyMap<string, Done> = new Map();
  readonly #sent = new Map<string, Promise<void>>();
  readonly #holding: Holding;
  readonly #about: About;

  constructor(holding: Holding, about: About) {
    this.#holding = holding;
    this.#about = about;
  }

  get all(): ReadonlyMap<string, Done> {
    return this.#all;
  }

  /** The person said it, and in a moment the server hears it. */
  decide(id: string, name: string, { send, ...what }: Decision): void {
    this.#put(id, { ...what, isOnItsWay: true });
    this.#about.left(id, what.choice);
    this.#holding.hold({
      back: () => {
        this.#put(id, undefined);
        this.#about.back(id);
      },
      send: (isLeaving) => {
        const sent = send(isLeaving).then(
          (undo) => this.settled(id, name, { ...what, ...(undo?.length && { undo }) }),
          (why: unknown) => {
            this.#put(id, undefined);
            this.#about.refused(id, name, why);
          },
        );
        this.#sent.set(id, sent);
        void sent.then(() => this.#sent.get(id) === sent && this.#sent.delete(id));
      },
    });
  }

  /** The server took it. */
  settled(id: string, name: string, done: Done): void {
    this.#put(id, done);
    this.#about.done(id, done, name);
  }

  get canTakeBack(): boolean {
    const [, last] = this.#last ?? [];
    return last?.undo !== undefined || last?.isOnItsWay === true;
  }

  async takeBackLast(): Promise<void> {
    if (this.#last) await this.takeBack(this.#last[0]);
  }

  async takeBack(id: string): Promise<void> {
    const isHeld = this.#all.get(id)?.isOnItsWay && !this.#sent.has(id);
    if (isHeld) return void this.#holding.drop();
    await this.#sent.get(id);
    const undo = this.#all.get(id)?.undo;
    if (!undo) return;
    await this.#about.takeBack(id, undo);
    this.#put(id, undefined);
  }

  get #last(): [string, Done] | undefined {
    return [...this.#all].at(-1);
  }

  #put(id: string, done: Done | undefined): void {
    const all = new Map(this.#all);
    // The one that was said last stands last, but an answer of the server is no new word of the person.
    if (done && !all.get(id)?.isOnItsWay) all.delete(id);
    if (done) all.set(id, done);
    else all.delete(id);
    this.#all = all;
    this.#about.changed();
  }
}
