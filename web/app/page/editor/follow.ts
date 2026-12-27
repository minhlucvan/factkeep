import type { JSONContent } from "@tiptap/core";
import type { Node as Part } from "@tiptap/pm/model";

/** What the server takes for each part: its number if nobody touched it, or what stands there now. */
export type Left = { same: number } | { was?: number; node: JSONContent };

/** Where the text on the screen changes, if a change of someone else is laid in: these parts go, and those come. */
export type Change = { from: number; to: number; parts: readonly Part[]; old: Range };
/** Both changed the same part. */
export type Clash = { before: readonly Part[]; mine: readonly Part[]; theirs: readonly Part[]; from: number; to: number; old: Range };

type Range = { from: number; to: number; by: readonly Known[] };
/** `isOwn`: it was written here. The server may have another form for the same words, such as no space at the end. */
type Known = { part: Part; isOwn: boolean };
/** These parts of one list stand for those of another. */
type Hunk = { a: number; b: number; c: number; d: number };

/** So many pairs of parts are compared at most. Beyond it, all in between counts as changed. */
const MOST = 4_000_000;

const isSame = (one: Part, other: Part): boolean => one === other || one.eq(other);
const words = (part: Part): string => part.textBetween(0, part.content.size, "", ({ attrs }) => String(attrs["text"] ?? "")).replace(/\s+/g, "");
const isSaid = ({ part, isOwn }: Known, other: Part): boolean => isSame(part, other) || (isOwn && part.type === other.type && part.attrs["word"] === other.attrs["word"] && words(part) === words(other));

/** For each part of the first list, where it stands in the second. In order, so a part that moved is not found. */
function pairs<A, B>(one: readonly A[], two: readonly B[], is: (a: A, b: B) => boolean): (number | undefined)[] {
  const found: (number | undefined)[] = one.map(() => undefined);
  let first = 0;
  while (first < one.length && first < two.length && is(one[first]!, two[first]!)) found[first] = first++;
  let [endOne, endTwo] = [one.length, two.length];
  while (endOne > first && endTwo > first && is(one[endOne - 1]!, two[endTwo - 1]!)) found[--endOne] = --endTwo;
  const [high, wide] = [endOne - first, endTwo - first];
  if (!high || !wide || high * wide > MOST) return found;
  // How many can still be found from here on.
  const rest = new Uint32Array((high + 1) * (wide + 1));
  const at = (a: number, b: number) => a * (wide + 1) + b;
  for (let a = high - 1; a >= 0; a--) {
    for (let b = wide - 1; b >= 0; b--) rest[at(a, b)] = is(one[first + a]!, two[first + b]!) ? rest[at(a + 1, b + 1)]! + 1 : Math.max(rest[at(a + 1, b)]!, rest[at(a, b + 1)]!);
  }
  for (let a = 0, b = 0; a < high && b < wide; ) {
    if (is(one[first + a]!, two[first + b]!)) found[first + a++] = first + b++;
    else if (rest[at(a + 1, b)]! >= rest[at(a, b + 1)]!) a++;
    else b++;
  }
  return found;
}

/** What lies between the parts that were found. */
function hunks(found: readonly (number | undefined)[], length: number): Hunk[] {
  const all: Hunk[] = [];
  let [a, c] = [0, 0];
  [...found, length].forEach((d, b) => {
    if (d === undefined) return;
    if (a < b || c < d) all.push({ a, b, c, d });
    [a, c] = [b + 1, d + 1];
  });
  return all;
}

/** Follows a page that others change too. `#old` is what the screen and the server had in common, and `#theirs` is what
 * the server has now. What lies between them was not shown yet. */
export class Follow {
  #version: number;
  #old: readonly Known[];
  #theirs: readonly Part[];

  constructor(version: number, theirs: readonly Part[]) {
    this.#version = version;
    this.#theirs = theirs;
    this.#old = theirs.map((part) => ({ part, isOwn: false }));
  }

  /** The version that `left` counts from. */
  get version(): number {
    return this.#version;
  }

  /** The server has a newer version, by someone else. */
  heard(version: number, theirs: readonly Part[]): void {
    if (version <= this.#version) return;
    this.#version = version;
    this.#theirs = theirs;
  }

  /** The server saved what stood here when `look` was asked, and has this now. */
  saved(sent: readonly Part[], version: number, theirs: readonly Part[]): void {
    const kept = new Map(pairs(this.#old, sent, (one, part) => isSame(one.part, part)).map((at, old) => [at, this.#old[old]]));
    this.#old = sent.map((part, at) => kept.get(at) ?? { part, isOwn: true });
    if (version >= this.#version) [this.#version, this.#theirs] = [version, theirs];
  }

  /** Whether someone wrote here since the last save. */
  isTouched(mine: readonly Part[]): boolean {
    return mine.length !== this.#old.length || mine.some((part, at) => !isSame(part, this.#old[at]!.part));
  }

  /** These changes stand on the screen now, or the person chose between both. */
  shown(changes: readonly { old: Range }[]): void {
    const all = [...this.#old];
    for (const { old } of changes.toSorted((one, two) => two.old.from - one.old.from)) all.splice(old.from, old.to - old.from, ...old.by);
    this.#old = all;
  }

  /** What to send, what of the others can be laid in, and where both changed the same part. While there is a clash,
   * nobody may send `left`: it has only the words of this person. */
  look(mine: readonly Part[]): { left: Left[]; changes: Change[]; clashes: Clash[] } {
    const [old, theirs] = [this.#old, this.#theirs];
    const toTheirs = pairs(old, theirs, isSaid);
    const toMine = pairs(old, mine, (one, part) => isSame(one.part, part));
    const own = hunks(toMine, mine.length);
    const changes: Change[] = [];
    const clashes: Clash[] = [];
    for (const { a, b, c, d } of hunks(toTheirs, theirs.length)) {
      const come = theirs.slice(c, d);
      // An empty line of this person is no change of someone else: the server does not keep it.
      if (c === d && old.slice(a, b).every(({ part, isOwn }) => isOwn && !words(part))) continue;
      const range: Range = { from: a, to: b, by: come.map((part) => ({ part, isOwn: false })) };
      const met = own.filter((one) => one.a < b && a < one.b);
      const from = a + own.reduce((sum, one) => (one.b <= a ? sum + one.d - one.c - (one.b - one.a) : sum), 0);
      if (!met.length) {
        changes.push({ from, to: from + b - a, parts: come, old: range });
        continue;
      }
      const [start, end] = [met[0]!, met.at(-1)!];
      const place = { from: start.c - Math.max(0, start.a - a), to: end.d + Math.max(0, b - end.b) };
      const here = mine.slice(place.from, place.to);
      // Both did the same.
      if (here.length === come.length && here.every((part, at) => isSame(part, come[at]!))) changes.push({ ...place, parts: come, old: range });
      else clashes.push({ before: old.slice(a, b).map(({ part }) => part), mine: here, theirs: come, ...place, old: range });
    }
    return { left: this.#left(mine, toMine, toTheirs, changes), changes, clashes };
  }

  #left(mine: readonly Part[], toMine: readonly (number | undefined)[], toTheirs: readonly (number | undefined)[], changes: readonly Change[]): Left[] {
    const numbers = new Map<Part, number>(this.#theirs.map((part, at) => [part, at]));
    const same: (number | undefined)[] = mine.map(() => undefined);
    const free = new Set(this.#theirs.keys());
    const use = (number: number) => (free.delete(number), number);
    toMine.forEach((at, was) => {
      const number = toTheirs[was];
      if (at !== undefined && number !== undefined) same[at] = use(number);
    });
    for (const { parts } of changes) for (const part of parts) use(numbers.get(part)!);
    mine.forEach((part, at) => {
      if (same[at] !== undefined) return;
      const moved = [...free].find((number) => isSame(this.#theirs[number]!, part));
      if (moved !== undefined) same[at] = use(moved);
    });
    const left: Left[] = [];
    let last = -1;
    const add = (number: number) => left.push({ same: (last = number) });
    for (let at = 0; at <= mine.length; at++) {
      // Several can stand at one place: something that came in, and then a part that is another one now.
      const here = changes.filter(({ from }) => from === at);
      for (const { parts } of here) for (const part of parts) add(numbers.get(part)!);
      const to = Math.max(at, ...here.map((one) => one.to));
      if (to > at) {
        at = to - 1;
        continue;
      }
      const part = mine[at];
      if (!part) break;
      const number = same[at];
      if (number !== undefined) {
        add(number);
        continue;
      }
      const was = last + 1;
      if (free.has(was)) last = use(was);
      left.push({ ...(last === was && { was }), node: part.toJSON() as JSONContent });
    }
    return left;
  }
}
