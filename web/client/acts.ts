import { later as soon, waitAfter, type Later } from "./later.ts";
import type { Records } from "./records.ts";
import type { Commit, Id } from "./shapes.ts";
import { Watchers } from "./watchers.ts";

export type Reply =
  | { kind: "done"; version: number; at: Commit }
  /** Someone was faster. This version is theirs. */
  | { kind: "clash"; version: number; at: Commit }
  | { kind: "refused"; why: string };

export type Act<Change> = {
  /** Sent each time, so that the server does it once. */
  number: string;
  id: Id;
  change: Change;
  /** `lost` means that no answer came, and that it is sent again. */
  state: "waiting" | "sending" | "lost" | "stored" | "clash" | "refused";
  /** The version that it made, or the one that was faster. */
  version?: number;
  why?: string;
};

export type Rules<Value, Change> = {
  /** Throws or rejects only if no answer came. */
  send: (number: string, id: Id, change: Change) => Promise<Reply>;
  /** How a page looks with this change. Without it, a change is only shown when the server has it. */
  apply: (value: Value, change: Change) => Value;
  /** A yes, a right, the trash: these are never shown before the server said so. */
  isShownEarly: (change: Change) => boolean;
  /** A change that waited behind another one of the same person, made to fit on what that one became. */
  follow?: (change: Change, before: Change, version: number) => Change;
};

const named = (): string =>
  [...crypto.getRandomValues(new Uint8Array(16))].map((byte) => byte.toString(16).padStart(2, "0")).join("");

/** Changes on their way. One at a time for each page, and the others wait behind it. */
export class Acts<Value, Change> {
  #all = new Map<Id, Act<Change>[]>();
  #ends = new Map<Id, () => void>();
  #watchers = new Watchers();
  #tries = new Map<string, number>();
  readonly #records: Records<Value>;
  readonly #rules: Rules<Value, Change>;
  readonly #later: Later;

  constructor(records: Records<Value>, rules: Rules<Value, Change>, later: Later = soon) {
    this.#records = records;
    this.#rules = rules;
    this.#later = later;
  }

  send(id: Id, change: Change): string {
    const act: Act<Change> = { number: named(), id, change, state: "waiting" };
    this.#put(id, [...this.of(id), act]);
    this.#next(id);
    return act.number;
  }

  of(id: Id): readonly Readonly<Act<Change>>[] {
    return this.#all.get(id) ?? [];
  }

  /** Those that the server has not stored, on all pages. */
  get waiting(): readonly Readonly<Act<Change>>[] {
    return [...this.#all.values()].flat().filter((act) => act.state !== "stored");
  }

  /** The page as the person left it: what we know, with their own changes on top. */
  shown(id: Id): Value | undefined {
    const read = this.#records.read(id);
    if (!("value" in read) || read.value === undefined) return undefined;
    // What waits for a choice is shown beside the page and not in it.
    const onTop = this.of(id).filter((act) => act.state !== "clash" && act.state !== "refused");
    return onTop
      .filter((act) => this.#rules.isShownEarly(act.change))
      .reduce<Value>((value, act) => this.#rules.apply(value, act.change), read.value);
  }

  /** The person chose in a conflict: a change that knows the version of the others, or theirs. */
  choose(number: string, change?: Change): void {
    this.#leave(number, ["clash"], change);
  }

  /** The person read why it was refused. */
  dismiss(number: string): void {
    this.#leave(number, ["refused"]);
  }

  watch(id: Id, tell: () => void): () => void {
    return this.#watchers.add(id, tell);
  }

  /** Calls after each change on any page. */
  watchAll(tell: () => void): () => void {
    return this.#watchers.add("", tell);
  }

  /** Gives how many were not stored. */
  forget(): number {
    const lost = this.waiting.length;
    const ids = [...this.#all.keys()];
    for (const id of ids) this.#put(id, []);
    return lost;
  }

  #leave(number: string, from: Act<Change>["state"][], change?: Change): void {
    for (const [id, acts] of this.#all) {
      const at = acts.findIndex((act) => act.number === number && from.includes(act.state));
      if (at < 0) continue;
      // It takes the place of the old one, so what waited behind it still comes after it.
      const instead: Act<Change>[] = change === undefined ? [] : [{ number: named(), id, change, state: "waiting" }];
      this.#put(id, [...acts.slice(0, at), ...instead, ...acts.slice(at + 1)]);
      this.#next(id);
      return;
    }
  }

  #put(id: Id, acts: Act<Change>[]): void {
    if (acts.length > 0) {
      this.#all.set(id, acts);
      if (!this.#ends.has(id)) this.#ends.set(id, this.#records.watch(id, () => this.#arrived(id)));
    } else {
      this.#all.delete(id);
      this.#ends.get(id)?.();
      this.#ends.delete(id);
    }
    this.#watchers.tell(id);
    this.#watchers.tell("");
  }

  /** A stored change leaves when the text that has it is here. */
  #arrived(id: Id): void {
    const read = this.#records.read(id);
    // A save tells the records at once, so what is fresh there has it.
    const isHere = read.state === "gone" || read.state === "fresh";
    const acts = this.#all.get(id) ?? [];
    const left = acts.filter((act) => !isHere || act.state !== "stored");
    if (left.length < acts.length) this.#put(id, left);
  }

  #next(id: Id): void {
    const first = this.#all.get(id)?.find((act) => act.state !== "stored" && act.state !== "refused");
    if (first?.state !== "waiting") return;
    this.#go(first);
  }

  #go(act: Act<Change>): void {
    this.#set(act, { state: "sending" });
    this.#rules.send(act.number, act.id, act.change).then(
      (reply) => this.#answered(act, reply),
      () => {
        if (!this.#isHere(act)) return;
        const tries = (this.#tries.get(act.number) ?? 0) + 1;
        this.#tries.set(act.number, tries);
        this.#set(act, { state: "lost" });
        this.#later(waitAfter(tries), () => {
          if (this.#isHere(act)) this.#go(act);
        });
      },
    );
  }

  #answered(act: Act<Change>, reply: Reply): void {
    if (!this.#isHere(act)) return;
    this.#tries.delete(act.number);
    if (reply.kind === "refused") {
      this.#set(act, { state: "refused", why: reply.why });
    } else {
      const { version, at } = reply;
      this.#set(act, { state: reply.kind === "done" ? "stored" : "clash", version });
      if (reply.kind === "done") {
        const { follow } = this.#rules;
        for (const other of this.of(act.id)) {
          if (follow && other.state === "waiting") this.#set(other, { change: follow(other.change, act.change, version) });
        }
      }
      this.#records.heard(act.id, version, at);
      this.#arrived(act.id);
    }
    this.#next(act.id);
  }

  #isHere(act: Act<Change>): boolean {
    return this.of(act.id).includes(act);
  }

  #set(act: Readonly<Act<Change>>, now: Partial<Act<Change>>): void {
    Object.assign(act, now);
    this.#put(act.id, [...this.of(act.id)] as Act<Change>[]);
  }
}
