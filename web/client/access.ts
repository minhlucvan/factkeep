import type { Tab } from "./news.ts";

/** Everything that this tab knows of a space. */
export type Known = {
  /** How many changes and typed words are not saved. */
  unsaved: () => number;
  /** Forgets all of it. */
  forget: () => void;
};

/** `here`: all is well. `covered`: the login ended, and nothing may be read until the same person is back.
 * `left`: this tab knows nothing of the space any more. */
export type State = { is: "here" } | { is: "covered" } | { is: "left"; lost: number; why: "signed out" | "no longer in" | "someone else" };

type Word = { say: "covered" } | { say: "back"; who: string } | { say: "left"; why: "signed out" | "no longer in" } | { say: "count"; of: string } | { say: "has"; of: string; unsaved: number };

/** How long the other tabs have to say what they did not save. */
const ANSWERS = 300;

/** Whether this person may see the space, the same in all tabs of the browser. */
export class Access {
  #state: State = { is: "here" };
  #others = 0;
  #asked = "";
  readonly #who: string;
  readonly #known: Known;
  readonly #tell: (state: State) => void;
  readonly #channel: ReturnType<Tab["channel"]>;

  /** `who` is the name of the person, and `name` the space. */
  constructor(name: string, who: string, known: Known, tell: (state: State) => void, channel: Tab["channel"]) {
    this.#who = who;
    this.#known = known;
    this.#tell = tell;
    this.#channel = channel(`access ${name}`);
    this.#channel.onmessage = ({ data }: MessageEvent<Word>) => this.#hear(data);
  }

  get state(): State {
    return this.#state;
  }

  /** How many changes and typed words are not saved, in all tabs. Asked before a person signs out. */
  async unsaved(): Promise<number> {
    const of = `${Date.now()} ${Math.random()}`;
    this.#asked = of;
    this.#others = 0;
    this.#channel.postMessage({ say: "count", of } satisfies Word);
    await new Promise((done) => setTimeout(done, ANSWERS));
    return this.#others + this.#known.unsaved();
  }

  /** The login ended by itself. The words stay, and nobody can read them. */
  loginEnded(): void {
    this.#say({ say: "covered" });
  }

  /** Someone is signed in again. */
  isBack(who: string): void {
    this.#say({ say: "back", who });
  }

  leave(why: "signed out" | "no longer in"): void {
    this.#say({ say: "left", why });
  }

  #say(word: Word): void {
    this.#channel.postMessage(word);
    this.#hear(word);
  }

  #hear(word: Word): void {
    if (word.say === "count") {
      this.#channel.postMessage({ say: "has", of: word.of, unsaved: this.#known.unsaved() } satisfies Word);
    } else if (word.say === "has") {
      if (word.of === this.#asked) this.#others += word.unsaved;
    } else if (this.#state.is === "left") {
      // There is nothing left to cover, and nothing comes back by itself.
    } else if (word.say === "left") {
      this.#leave(word.why);
    } else if (word.say === "covered") {
      this.#set({ is: "covered" });
    } else if (word.who !== this.#who) {
      this.#leave("someone else");
    } else {
      this.#set({ is: "here" });
    }
  }

  #leave(why: Extract<State, { is: "left" }>["why"]): void {
    const lost = this.#known.unsaved();
    this.#known.forget();
    this.#set({ is: "left", lost, why });
  }

  #set(state: State): void {
    if (state.is === this.#state.is) return;
    this.#state = state;
    this.#tell(state);
  }
}
