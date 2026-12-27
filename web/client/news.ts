import { later as soon, waitAfter, type Later } from "./later.ts";
import type { Change, Changes, Commit } from "./shapes.ts";
import { Refusal } from "./wire.ts";

/** What the news needs of the server. */
export type Line = {
  head: (signal?: AbortSignal) => Promise<Commit>;
  changed: (since: Commit, wait: number, signal?: AbortSignal) => Promise<Changes>;
};

/** What the news needs of the browser. A test gives its own. */
export type Tab = {
  /** Runs `hold` while no other tab does, and until `signal` ends it. Missing without TLS. */
  alone?: (name: string, signal: AbortSignal, hold: () => Promise<void>) => Promise<void>;
  /** Speaks to the other tabs. */
  channel: (name: string) => Pick<BroadcastChannel, "postMessage" | "close" | "onmessage">;
  isSeen: () => boolean;
  /** Calls when the tab comes into sight or leaves it. Gives back what ends it. */
  watchSeen: (tell: () => void) => () => void;
};

export type Rules = {
  /** These changed, and the space stands at `upto`. */
  changed: (changed: Change[], upto: Commit) => void;
  /** The server was put back to an older state: whatever is known may be wrong. */
  afresh: (upto: Commit) => void;
  /** Whether the server answers. */
  away: (isAway: boolean) => void;
  /** The login ended, or this person is no longer in the space. */
  ended: (why: Refusal) => void;
};

/** One tab to the others. `isAfresh` means that the server was put back. */
type Told = { changed: Change[]; from: Commit; upto: Commit; isAfresh?: true };

/** How long the server may hold a question without news, in seconds. */
const WAIT = 15;
/** How many milliseconds an answer may be late. After that, something between here and the server holds it back. */
const LATE = 5_000;
/** After this many milliseconds without a word, a tab asks by itself. */
export const SILENCE = WAIT * 1_000 + LATE;

/** Tells what changed. One tab of the browser asks the server, and tells the others.
 *
 * Each tab knows by itself up to where it heard. So whatever is lost on the way between two tabs, it asks for it. */
export class News {
  #at: Commit | undefined;
  #isAway = false;
  /** The server had more than it told at once. */
  #hasMore = false;
  #tries = 0;
  /** Counts what was heard, so that silence is noticed. */
  #heard = 0;
  readonly #end = new AbortController();
  readonly #line: Line;
  readonly #rules: Rules;
  readonly #tab: Tab;
  readonly #later: Later;
  readonly #channel: ReturnType<Tab["channel"]>;

  constructor(name: string, line: Line, rules: Rules, tab: Tab, later: Later = soon) {
    this.#line = line;
    this.#rules = rules;
    this.#tab = tab;
    this.#later = later;
    this.#channel = tab.channel(`news ${name}`);
    this.#channel.onmessage = ({ data }: MessageEvent<Told>) => void this.#told(data);
    const { signal } = this.#end;
    if (tab.alone) {
      // The name of a lock is for all tabs, and it goes to the next tab when this one closes.
      tab.alone(`news ${name}`, signal, () => this.#ask(() => true)).catch(() => undefined);
      const unwatch = tab.watchSeen(() => void this.#catchUp());
      signal.addEventListener("abort", unwatch);
      this.#listen();
    } else {
      void this.#ask(() => tab.isSeen());
    }
  }

  /** Nothing is asked or told any more. */
  end(): void {
    this.#end.abort();
    this.#channel.onmessage = null;
    this.#channel.close();
  }

  /** Asks and waits, over and over, while `may` says so. */
  async #ask(may: () => boolean): Promise<void> {
    const { signal } = this.#end;
    while (!signal.aborted) {
      if (!may()) {
        await this.#changesSight();
        continue;
      }
      // A tab that leaves sight gives its connection back, or many tabs would hold up all others.
      const stop = new AbortController();
      const unwatch = this.#tab.watchSeen(() => void (may() || stop.abort()));
      const isGood = await this.#once(this.#isAway ? 0 : WAIT, stop.signal);
      unwatch();
      if (!isGood && !stop.signal.aborted) await this.#pause(waitAfter(++this.#tries));
    }
  }

  /** One question. Gives whether an answer came. */
  async #once(wait: number, stop?: AbortSignal): Promise<boolean> {
    const { signal: end } = this.#end;
    const stopped = new AbortController();
    const signal = AbortSignal.any([end, stopped.signal, ...(stop ? [stop] : [])]);
    let isOver = false;
    this.#later(wait * 1_000 + LATE, () => void (isOver || stopped.abort()));
    try {
      if (this.#at === undefined) {
        const upto = await this.#line.head(signal);
        if (end.aborted) return true;
        // Two parts of this tab may ask at the same time, and it begins once.
        if (this.#at === undefined) this.#begin(upto);
      } else {
        const from = this.#at;
        const { changed, upto, more } = await this.#line.changed(from, wait, signal);
        if (end.aborted) return true;
        this.#hasMore = more;
        this.#take({ changed, from, upto });
        this.#channel.postMessage({ changed, from, upto } satisfies Told);
        // Many agents write all the time, and one drawing for each second is enough.
        if (changed.length && !more && wait) await this.#pause(1_000);
      }
      this.#tries = 0;
      this.#answers(true);
      return true;
    } catch (error) {
      if (end.aborted || stop?.aborted) return false;
      if (error instanceof Refusal && (error.status === 401 || error.code === "no_space")) {
        this.end();
        this.#rules.ended(error);
      } else if (error instanceof Refusal && error.code === "unknown_commit") {
        this.#at = undefined;
        this.#isPutBack = true;
      } else {
        this.#answers(false);
      }
      return false;
    } finally {
      isOver = true;
    }
  }

  #isPutBack = false;

  #begin(upto: Commit): void {
    this.#at = upto;
    this.#rules.afresh(upto);
    if (this.#isPutBack) this.#channel.postMessage({ changed: [], from: upto, upto, isAfresh: true } satisfies Told);
    this.#isPutBack = false;
  }

  /** Another tab asked. */
  async #told(told: Told): Promise<void> {
    this.#heard++;
    if (told.isAfresh) return this.#begin(told.upto);
    // This tab begins where it asks for the first time, and not where another one is.
    if (this.#at === undefined || told.from > this.#at) await this.#catchUp();
    else this.#take(told);
    this.#answers(true);
  }

  #take({ changed, upto }: Told): void {
    this.#heard++;
    const at = this.#at ?? 0;
    if (upto <= at) return;
    this.#at = upto;
    this.#rules.changed(
      changed.filter((one) => one.commit > at),
      upto,
    );
  }

  #isCatching = false;

  /** Asks once without waiting, for what this tab may have missed. */
  async #catchUp(): Promise<void> {
    if (this.#isCatching || this.#end.signal.aborted || !this.#tab.isSeen()) return;
    this.#isCatching = true;
    this.#hasMore = false;
    while ((await this.#once(0)) && this.#hasMore);
    this.#isCatching = false;
  }

  /** The tab that asks may be stopped by the browser, or say nothing. */
  #listen(): void {
    const heard = this.#heard;
    this.#later(SILENCE, () => {
      if (this.#end.signal.aborted) return;
      if (heard === this.#heard) void this.#catchUp();
      this.#listen();
    });
    if (this.#at === undefined) void this.#catchUp();
  }

  #answers(does: boolean): void {
    if (this.#isAway !== does) return;
    this.#isAway = !does;
    this.#rules.away(!does);
  }

  #pause(wait: number): Promise<void> {
    return new Promise((done) => {
      this.#later(wait, done);
      this.#end.signal.addEventListener("abort", () => done(), { once: true });
    });
  }

  #changesSight(): Promise<void> {
    return new Promise((done) => {
      const unwatch = this.#tab.watchSeen(() => {
        unwatch();
        done();
      });
      this.#end.signal.addEventListener("abort", () => done(), { once: true });
    });
  }
}

/** The tab of a real browser. */
export function thisTab(): Tab {
  // Without TLS there are no locks, whatever the types say.
  const locks = navigator.locks as LockManager | undefined;
  return {
    ...(locks && {
      alone: (name: string, signal: AbortSignal, hold: () => Promise<void>) => locks.request(name, { signal }, hold),
    }),
    channel: (name) => new BroadcastChannel(name),
    isSeen: () => !document.hidden,
    watchSeen: (tell) => {
      document.addEventListener("visibilitychange", tell);
      return () => document.removeEventListener("visibilitychange", tell);
    },
  };
}
