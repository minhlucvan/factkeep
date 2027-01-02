import { Access, type State } from "./access.ts";
import { Answers } from "./answers.ts";
import { forgetMacros, keepMacros } from "./kept.ts";
import { News, type Tab } from "./news.ts";
import { plainly } from "./plain.ts";
import type { Commit, FileOpened, Id, Me, Page, Role } from "./shapes.ts";
import { Watchers } from "./watchers.ts";
import { Refusal, type Wire } from "./wire.ts";
import { Words } from "./words.ts";

type Kept = { readonly isSaved: boolean; now: () => void; forget: () => void; watch: (tell: () => void) => () => void };
const SAVED = "saved";

/** All that this tab knows of one space, for one person. */
export class Space {
  me: Me;
  readonly answers: Answers;
  readonly words = new Words();
  readonly access: Access;
  /** What a person changes on a page and what is saved piece by piece, by page. It outlives the page on the screen. */
  readonly #kept = new Map<Id, { one: Kept; end: () => void }>();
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
    // Whoever was here before may have lost their login while no page was open.
    forgetMacros((who) => who.startsWith(`${me.workspace} `) && who !== `${me.workspace} ${me.name}`);
    wire.stay(`/s/${me.workspace}`);
    wire.heard(at);
    this.answers = new Answers(async (question) => {
      const { at: stood, value } = await this.#watched(wire.ask(question));
      return { at: stood, value: plainly(value) };
    });
    const known = {
      unsaved: () => this.unsaved,
      forget: () => {
        this.words.forget();
        keepMacros(`${me.workspace} ${me.name}`, []);
        for (const { one, end } of this.#kept.values()) {
          end();
          one.forget();
        }
        this.#kept.clear();
        this.#watchers.tell(SAVED);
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
  async act<Value>(path: string, body: unknown, touches: readonly string[], isLeaving = false): Promise<Value> {
    this.#sends(1);
    try {
      const said = await this.#watched(this.#wire.act<Value>(path, body, isLeaving));
      for (const question of touches) this.answers.again(question);
      return said;
    } finally {
      this.#sends(-1);
    }
  }

  /** Asks again who this is, after the name of the person or of the space changed, and shows it everywhere. */
  async refreshMe(): Promise<void> {
    this.me = await this.#watched(this.#wire.me());
    this.#watchers.tell("");
  }

  /** Sends the bytes of a file, for a page that names them later. */
  async keepFile(sha256: string, bytes: Blob, stop: AbortSignal): Promise<void> {
    this.#sends(1);
    try {
      await this.#watched(this.#wire.keepFile(sha256, bytes, stop));
    } finally {
      this.#sends(-1);
    }
  }

  /** Whether the server answers at this moment. */
  isThere(): Promise<boolean> {
    return this.#watched(this.#wire.me()).then(
      () => true,
      (why: unknown) => why instanceof Refusal,
    );
  }

  /** A picture or another file that lies in a version, and in a folder where in it. */
  file(key: string, version: number, path?: string): Promise<Blob> {
    return this.#watched(this.#wire.file(`/api/content?${new URLSearchParams({ key, version: String(version), ...(path !== undefined && { path }) })}`));
  }

  /** A built part of the app, to give it into a closed frame. */
  part(address: string): Promise<Blob> {
    return this.#watched(this.#wire.part(address));
  }

  /** Where a frame finds a page that an agent made or a view's page in HTML. The address is good for a short time.
   * `past` says that it is a view of a past day, where scripts stay off unless the viewer trusted them for themselves. */
  async framed(key: string, version: number, path?: string, past = false): Promise<string> {
    return (await this.#watched(this.#wire.act<{ frame: string }>("/api/frame", { key, version, ...(path !== undefined && { path }), ...(past && { past: true }) }))).frame;
  }

  /** Says that this person has looked at a page as it was at `upto`: it is no news for them any more. What came later stays
   * new. It is no work of theirs, so nothing shows that it is on its way or that it did not arrive. */
  async looked(page: string, upto: Commit, touches: readonly string[]): Promise<void> {
    try {
      await this.#watched(this.#wire.act("/v1/do/page.seen", { upto, page }));
      for (const question of touches) this.answers.again(question);
    } catch {
      // The page stays new, and the next look says it again.
    }
  }

  /** Whether the server has all that this person did here. Words that nobody sent yet are `not all`. */
  get saved(): "all" | "on its way" | "not all" {
    if (this.#sending > 0) return "on its way";
    return this.unsaved ? "not all" : "all";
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

  /** One page as it is stored, letter by letter. Answers have a mark in the place of what nobody sees, and whoever gives a
   * text back must not write that mark. */
  async asStored(key: string, version?: number): Promise<Page> {
    return (await this.#watched(this.#wire.page(key, version))).value;
  }

  /** The same for one file of a page that is a folder. */
  fileAsStored(key: string, path: string): Promise<FileOpened> {
    return this.#watched(this.#wire.opened(key, path));
  }

  /** What is saved piece by piece on this page. */
  keptAt(page: Id): Kept | undefined {
    return this.#kept.get(page)?.one;
  }
  keep(page: Id, one: Kept): void {
    this.#kept.get(page)?.end();
    this.#kept.set(page, { one, end: one.watch(() => this.#watchers.tell(SAVED)) });
  }

  /** How much is not saved. */
  get unsaved(): number {
    return (this.words.isEmpty ? 0 : 1) + [...this.#kept.values()].filter(({ one }) => !one.isSaved).length;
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
    // The login is for all spaces, so with it go the macros of all.
    if (state.is === "covered" || (state.is === "left" && state.why !== "no longer in")) forgetMacros();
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
