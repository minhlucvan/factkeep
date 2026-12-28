import { later as soon, waitAfter, type Later } from "./later.ts";
import type { Commit, NewsEvent, NewsTold, Role } from "./shapes.ts";
import { Refusal } from "./wire.ts";

/** Up to where someone heard, for all spaces of this browser. Only the server can read it. */
type Mark = string;

/** What the news needs of the server. */
export type Line = {
  /** Keeps a line open and tells what comes. Everything up to `mark` is told by then. It ends when the server closes the
   * line, and gives how many milliseconds the server wants us to wait. */
  open: (from: Mark | undefined, tell: (event: NewsEvent, mark: Mark | undefined) => void, signal: AbortSignal) => Promise<number | undefined>;
  /** The same by asking. Without news, the server answers after `wait` seconds. */
  ask: (from: Mark | undefined, wait: number, signal: AbortSignal) => Promise<NewsTold>;
  /** Is refused if the login ended, or if this person is no longer in the space. */
  me: () => Promise<unknown>;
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
  /** The space stands at `upto`, and something in it is new. */
  changed: (upto: Commit) => void;
  /** The news begin here. If it is not the first time, whatever is known may be wrong. */
  afresh: (upto: Commit) => void;
  /** What this person may do here. */
  access: (role: Role) => void;
  /** Whether the server answers. */
  away: (isAway: boolean) => void;
  /** The login ended, or this person is no longer in the space. */
  ended: (why: Refusal) => void;
};

/** One tab to the others. `before` says up to where the line had told of each space, and `mark` goes with that. */
type Told = { before: Record<string, Commit>; event: NewsEvent; mark: Mark | undefined };

/** The lock and the channel are for all tabs of the browser, whichever space they show. */
const NAME = "news";
/** The line says something at least this often, in milliseconds. */
const BEAT = 8_000;
/** How many milliseconds something may be late. After that, something between here and the server holds it back. */
const LATE = 5_000;
/** After this many milliseconds without a word, a tab asks by itself. */
export const SILENCE = BEAT + LATE;
/** How often it asks and waits before it tries the line again. That is about a minute without news. */
const TURNS = 8;

/** Tells what changed. One tab of the browser has the line, and tells the others.
 *
 * Each tab knows by itself up to where it heard. So whatever is lost on the way between two tabs, it asks for it. */
export class News {
  #at: Commit | undefined;
  #mark: Mark | undefined;
  /** Up to where the line told of each space. Only the tab with the line has it. */
  #stands: Record<string, Commit> = {};
  #isAway = false;
  #tries = 0;
  /** Whether this tab holds the line, or tries to. */
  #leads = false;
  /** What ends each pause after a try without luck. */
  readonly #rests = new Set<() => void>();
  /** Counts what was heard, so that silence is noticed. */
  #heard = 0;
  /** Ends the line, and it opens again. */
  #cut: AbortController | undefined;
  readonly #end = new AbortController();
  readonly #space: string;
  readonly #line: Line;
  readonly #rules: Rules;
  readonly #tab: Tab;
  readonly #later: Later;
  readonly #channel: ReturnType<Tab["channel"]>;

  constructor(space: string, line: Line, rules: Rules, tab: Tab, later: Later = soon) {
    this.#space = space;
    this.#line = line;
    this.#rules = rules;
    this.#tab = tab;
    this.#later = later;
    this.#channel = tab.channel(NAME);
    this.#channel.onmessage = ({ data }: MessageEvent<Told>) => void this.#told(data);
    const { signal } = this.#end;
    if (tab.alone) {
      // The name of a lock is for all tabs, and it goes to the next tab when this one closes.
      tab.alone(NAME, signal, () => this.#lead(() => true)).catch(() => undefined);
      const unwatch = tab.watchSeen(() => void this.#catchUp());
      signal.addEventListener("abort", unwatch);
      this.#listen();
    } else {
      void this.#lead(() => tab.isSeen());
    }
  }

  /** Nothing is asked or told any more. */
  end(): void {
    this.#end.abort();
    this.#channel.onmessage = null;
    this.#channel.close();
  }

  /** The server gave an answer to something else, so it is there. The news are asked for once and at once. If they fail
   * again, the pauses go on where they were. */
  answered(): void {
    if (!this.#isAway || this.#end.signal.aborted) return;
    this.#answers(true);
    const rests = [...this.#rests];
    for (const goOn of rests) goOn();
    // Another tab has the line, and may rest for long.
    if (!rests.length && !this.#leads) void this.#catchUp();
  }

  /** Has the line while `may` says so, or asks and waits where no line comes through. */
  async #lead(may: () => boolean): Promise<void> {
    const { signal } = this.#end;
    this.#leads = true;
    let turns = 0;
    let hasFailed = false;
    while (!signal.aborted) {
      if (!may()) {
        await this.#changesSight();
        continue;
      }
      // A tab that leaves sight gives its connection back, or many tabs would hold up all others.
      const cut = (this.#cut = new AbortController());
      const unwatch = this.#tab.watchSeen(() => void (may() || cut.abort()));
      let isGood: boolean;
      if (turns > 0) {
        const wait = turns === TURNS || hasFailed || this.#isAway || this.#mark === undefined ? 0 : BEAT / 1_000;
        isGood = await this.#ask(wait, cut.signal, (event, mark) => this.#tell(event, mark));
        turns--;
      } else {
        const how = await this.#open(cut.signal);
        if (how === "held back") turns = TURNS;
        isGood = how !== "failed";
      }
      unwatch();
      hasFailed = !isGood && !cut.signal.aborted;
      if (hasFailed) await this.#rest();
    }
  }

  /** One line, until it ends. */
  async #open(cut: AbortSignal): Promise<"ended" | "held back" | "failed"> {
    const quiet = new AbortController();
    let words = 0;
    let isOver = false;
    const expect = (wait: number) => {
      const before = words;
      this.#later(wait, () => void (isOver || words !== before || quiet.abort()));
    };
    expect(LATE);
    try {
      const tell = (event: NewsEvent, mark: Mark | undefined) => {
        if (isOver || cut.aborted || this.#end.signal.aborted) return;
        words++;
        expect(SILENCE);
        this.#isGood();
        this.#tell(event, mark);
      };
      const wait = await this.#line.open(this.#mark, tell, AbortSignal.any([this.#end.signal, cut, quiet.signal]));
      if (words === 0) return "held back";
      await this.#pause(wait ?? 1_000);
      return "ended";
    } catch (error) {
      if (this.#end.signal.aborted || cut.aborted) return "ended";
      // There are too many lines, or nothing came through this one.
      if (quiet.signal.aborted || (error instanceof Refusal && error.status === 429)) return "held back";
      this.#failed(error);
      return "failed";
    } finally {
      isOver = true;
    }
  }

  /** One question. Gives whether an answer came. */
  async #ask(wait: number, cut: AbortSignal | undefined, tell: (event: NewsEvent, mark: Mark | undefined) => void): Promise<boolean> {
    const { signal: end } = this.#end;
    const late = new AbortController();
    let isOver = false;
    this.#later(wait * 1_000 + LATE, () => void (isOver || late.abort()));
    try {
      const { events, mark } = await this.#line.ask(this.#mark, wait, AbortSignal.any([end, late.signal, ...(cut ? [cut] : [])]));
      if (end.aborted || cut?.aborted) return true;
      this.#isGood();
      for (const event of events) if (!end.aborted) tell(event, undefined);
      // Only now is all of it told.
      if (!end.aborted) tell({ event: "beat" }, mark);
      // Many agents write all the time, and one drawing for each second is enough.
      if (wait && events.length) await this.#pause(1_000);
      return true;
    } catch (error) {
      if (!end.aborted && !cut?.aborted) this.#failed(error);
      return false;
    } finally {
      isOver = true;
    }
  }

  #isGood(): void {
    this.#tries = 0;
    this.#answers(true);
  }

  #failed(error: unknown): void {
    if (error instanceof Refusal && (error.status === 401 || error.code === "no_space")) {
      this.end();
      this.#rules.ended(error);
    } else {
      this.#answers(false);
    }
  }

  /** What the line says, to the other tabs and to this one. */
  #tell(event: NewsEvent, mark: Mark | undefined): void {
    if (event.event === "hello") this.#stands = Object.fromEntries(event.spaces.map(({ space, upto }) => [space, upto]));
    this.#channel.postMessage({ before: { ...this.#stands }, event, mark } satisfies Told);
    if (event.event === "changed" || event.event === "again") this.#stands[event.space] = event.upto;
    if (event.event === "ended") delete this.#stands[event.space];
    this.#mark = mark ?? this.#mark;
    this.#hear(event);
  }

  /** Another tab has the line, and says what came. */
  async #told({ before, event, mark }: Told): Promise<void> {
    const from = before[this.#space];
    // This tab begins where it asks for the first time. Later it asks if it missed a word, or if the line does not know
    // its space.
    if (this.#at === undefined || from === undefined || from > this.#at) return this.#catchUp();
    this.#hear(event);
    this.#mark = mark ?? this.#mark;
    this.#answers(true);
  }

  /** What an event means for the space of this tab. */
  #hear(event: NewsEvent): void {
    this.#heard++;
    if (event.event === "hello") {
      const own = event.spaces.find(({ space }) => space === this.#space);
      if (!own) return void this.#look();
      if (this.#at === undefined) this.#begin(own.upto);
      // A line that broke before its first mark begins anew, and what came between is not told.
      else this.#reaches(own.upto);
      this.#rules.access(own.role);
    } else if (event.event !== "beat" && event.space === this.#space) {
      if (event.event === "again") this.#begin(event.upto);
      if (event.event === "access") this.#rules.access(event.role);
      if (event.event === "ended") void this.#look();
      if (event.event === "changed") this.#reaches(event.upto);
    }
  }

  #reaches(upto: Commit): void {
    if (upto <= (this.#at ?? 0)) return;
    this.#at = upto;
    this.#rules.changed(upto);
  }

  #begin(upto: Commit): void {
    this.#at = upto;
    this.#rules.afresh(upto);
  }

  #isLooking = false;

  /** The news of this space ended. They do not say why, so this tab asks. */
  async #look(): Promise<void> {
    if (this.#isLooking) return;
    this.#isLooking = true;
    try {
      while (!this.#end.signal.aborted) {
        try {
          await this.#line.me();
          if (this.#end.signal.aborted) return;
          // Meanwhile this person signed in again, or was let in again.
          this.#at = this.#mark = undefined;
          this.#cut?.abort();
          return;
        } catch (error) {
          if (this.#end.signal.aborted) return;
          this.#failed(error);
          await this.#rest();
        }
      }
    } finally {
      this.#isLooking = false;
    }
  }

  #isCatching = false;

  /** Asks once without waiting, for what this tab may have missed. */
  async #catchUp(): Promise<void> {
    if (this.#isCatching || this.#end.signal.aborted || !this.#tab.isSeen()) return;
    this.#isCatching = true;
    await this.#ask(0, undefined, (event, mark) => {
      this.#mark = mark ?? this.#mark;
      this.#hear(event);
    });
    this.#isCatching = false;
  }

  /** The tab with the line may be stopped by the browser, or say nothing. */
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

  /** After a try without luck. Any answer of the server ends it. */
  async #rest(): Promise<void> {
    let goOn: () => void = () => undefined;
    const isBack = new Promise<void>((done) => (goOn = done));
    this.#rests.add(goOn);
    await Promise.race([this.#pause(waitAfter(++this.#tries)), isBack]);
    this.#rests.delete(goOn);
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
