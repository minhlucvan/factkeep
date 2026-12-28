import { Access, type State } from "./access.ts";
import { Answers } from "./answers.ts";
import { News, type Tab } from "./news.ts";
import { plainly } from "./plain.ts";
import type { Commit, Me, Role } from "./shapes.ts";
import { Watchers } from "./watchers.ts";
import { Refusal, type Wire } from "./wire.ts";
import { Words } from "./words.ts";

const SAVED = "saved";

/** All that this tab knows of one space, for one person. */
export class Space {
  me: Me;
  readonly answers: Answers;
  readonly words = new Words();
  readonly access: Access;
  isAway = false;
  #news: News | undefined;
  #hasBegun = false;
  #at: Commit;
  readonly #wire: Wire;
  readonly #tab: Tab;
  readonly #watchers = new Watchers();
  readonly #unwatch: () => void;

  /** `at` is where the space stood before anything else was asked. Without it, each first answer would count as old. */
  constructor(me: Me, at: Commit, wire: Wire, tab: Tab) {
    this.me = me;
    this.#at = this.#shown = at;
    this.#wire = wire;
    this.#tab = tab;
    wire.stay(`/s/${me.workspace}`);
    wire.heard(at);
    this.answers = new Answers(async (question) => {
      const { at: stood, value } = await this.#watched(wire.ask(question));
      return { at: stood, value: plainly(value) };
    });
    const known = {
      unsaved: () => (this.words.isEmpty ? 0 : 1),
      forget: () => {
        this.words.forget();
        this.answers.forget();
        wire.forget();
      },
    };
    this.access = new Access(me.workspace, me.name, known, (state) => this.#turned(state), tab.channel);
    this.#listen();
    this.#unwatch = tab.watchSeen(() => {
      this.#show();
      void this.#lookForLogin();
    });
  }

  /** Does something on the server, and asks again for what it touches. */
  async act<Value>(path: string, body: unknown, touches: readonly string[]): Promise<Value> {
    this.#sends(1);
    try {
      const said = await this.#watched(this.#wire.act<Value>(path, body));
      for (const question of touches) this.answers.again(question);
      return said;
    } finally {
      this.#sends(-1);
    }
  }

  /** Whether the server has all that this person did here. Words that nobody sent yet are `not all`. */
  get saved(): "all" | "on its way" | "not all" {
    if (this.#sending > 0) return "on its way";
    return this.words.isEmpty ? "all" : "not all";
  }

  watchSaved(tell: () => void): () => void {
    const ends = [this.#watchers.add(SAVED, tell), this.words.watchAny(tell)];
    return () => ends.forEach((end) => end());
  }

  #sending = 0;
  #sends(more: 1 | -1): void {
    const was = this.#sending > 0;
    this.#sending += more;
    if (this.#sending > 0 !== was) this.#watchers.tell(SAVED);
  }

  /** Calls when the server is away or back, and when this person may no longer read, or may again. */
  watch(tell: () => void): () => void {
    return this.#watchers.add("", tell);
  }

  end(): void {
    this.#news?.end();
    this.#unwatch();
  }

  #listen(): void {
    this.#news?.end();
    // The new news begin without a word about that.
    this.isAway = false;
    const rules = {
      changed: (upto: Commit) => {
        this.#at = upto;
        this.#wire.heard(upto);
        this.#show();
      },
      afresh: (upto: Commit) => {
        const isPutBack = upto < this.#at;
        this.#at = this.#shown = upto;
        if (isPutBack) this.#wire.forget();
        this.#wire.heard(upto);
        if (isPutBack) this.answers.afresh(upto);
        // The first word is no news.
        else if (this.#hasBegun) this.answers.renew(upto);
        else this.answers.changed(upto);
        this.#hasBegun = true;
      },
      access: (role: Role) => {
        if (role === this.me.role) return;
        this.me = { ...this.me, role };
        this.answers.renew(this.#at);
        this.#watchers.tell("");
      },
      away: (isAway: boolean) => {
        this.isAway = isAway;
        this.#watchers.tell("");
      },
      ended: (why: Refusal) => this.#ended(why),
    };
    const line = {
      open: this.#wire.open.bind(this.#wire),
      ask: this.#wire.askNews.bind(this.#wire),
      me: () => this.#wire.me(),
    };
    this.#news = new News(this.me.workspace, line, rules, this.#tab);
  }

  #isResting = false;
  /** Up to where the answers in sight were told. */
  #shown: Commit;

  /** A tab that nobody looks at asks for nothing. Many agents write all the time, and many tabs are open. So one drawing for
   * each second is enough, and the first comes at once. */
  #show(): void {
    if (this.#isResting || this.#shown === this.#at || !this.#tab.isSeen()) return;
    this.#shown = this.#at;
    this.answers.changed(this.#at);
    this.#isResting = true;
    setTimeout(() => {
      this.#isResting = false;
      this.#show();
    }, 1_000);
  }

  /** Any answer can say that the server is back or that the login ended, and not only the news. */
  async #watched<Value>(answer: Promise<Value>): Promise<Value> {
    try {
      const said = await answer;
      this.#news?.answered();
      return said;
    } catch (why) {
      if (why instanceof Refusal) {
        // A server that is too busy, or something before it, wants to be asked less and not more.
        if (!why.isPassing) this.#news?.answered();
        this.#ended(why);
      }
      throw why;
    }
  }

  #ended(why: Refusal): void {
    if (this.access.state.is !== "here") return;
    if (why.code === "no_space") this.access.leave("no longer in");
    else if (why.status === 401) this.access.loginEnded();
  }

  #turned(state: State): void {
    if (state.is === "here") this.#listen();
    else this.#news?.end();
    this.#watchers.tell("");
  }

  /** Whoever signed in in another tab comes back to this one. */
  async #lookForLogin(): Promise<void> {
    if (this.access.state.is !== "covered" || !this.#tab.isSeen()) return;
    const me = await this.#wire.me().catch(() => undefined);
    if (me) this.access.isBack(me.name);
  }
}
