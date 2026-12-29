import type { JSONContent } from "@tiptap/core";
import { Fragment, type Node as Part } from "@tiptap/pm/model";

/** What the server takes for each part: its number if nobody touched it, or what stands there now. */
export type Left = { same: number } | { was?: number; node: JSONContent };

/** Where the text on the screen changes, if a change of someone else is laid in: these parts go, and those come. With
 * `inside` only something in this one part changes, and all else in it stays, such as the cursor. */
export type Change = { from: number; to: number; parts: readonly Part[]; old: Range; inside?: readonly Change[] };
/** Both changed the same part. With `inside` it lies in this part, and `before`, `mine` and `theirs` are what is in there. */
export type Clash = { before: readonly Part[]; mine: readonly Part[]; theirs: readonly Part[]; from: number; to: number; old: Range; inside?: Clash };

type Range = { from: number; to: number; by: readonly Known[] };
/** `isOwn`: it was written here. `stored` is the form that the server gave it in its answer, such as without a space at the
 * end. All that comes later is compared with exactly that, so that no change of someone else is taken for it. */
type Known = { part: Part; isOwn: boolean; stored?: Part };
/** These parts of one list stand for those of another. */
type Hunk = { a: number; b: number; c: number; d: number };

/** So many pairs of parts are compared at most. Beyond it, all in between counts as changed. */
const MOST = 4_000_000;

const isSame = (one: Part, other: Part): boolean => one === other || one.eq(other);
const isLine = (part: Part): boolean => part.type.name === "paragraph" && !part.childCount;
const words = (part: Part): string => part.textBetween(0, part.content.size, "", ({ attrs }) => String(attrs["text"] ?? "")).replace(/\s+/g, "");
const atServer = ({ part, stored }: Known): Part => stored ?? part;
const isKnown = (one: Known, other: Part): boolean => isSame(atServer(one), other);
/** Whether this can be the form of the server for what was just sent to it. Nothing else may be compared like this. */
const isFormOf = (sent: Part, other: Part): boolean =>
  isSame(sent, other) || (sent.type === other.type && sent.attrs["word"] === other.attrs["word"] && (words(sent) === words(other) || (isJoined(sent) && hasSameLine(sent, other))));

const childrenOf = (part: Part): readonly Part[] => part.content.content;
/** Columns, a column and a part that opens are joined part by part, as the page is. `joining.json` has the
 * cases. The server refuses a save in such a box until it joins there too (`describe-properties`, 14.3). Any other box is one part. */
const isJoined = (part: Part): boolean => part.type.name === "toggle" || (part.type.name === "callout" && ["columns", "column"].includes(String(part.attrs["word"])));
/** Whether the first line of both is written the same: the word with its colour, the sign, the title, and what stands
 * behind it. */
function hasSameLine(one: Part, other: Part): boolean {
  const [title, its] = [one, other].map(({ firstChild }) => (firstChild?.type.name === "boxTitle" ? firstChild : null));
  return one.hasMarkup(other.type, other.attrs) && (title ? !!its && title.eq(its) : !its);
}

/** What is in a joined part, each with the form that the server has for it. */
function inOf({ part, isOwn, stored }: Known): Known[] {
  const own = childrenOf(part).map((part): Known => ({ part, isOwn }));
  return stored ? withForms(own, childrenOf(stored), () => undefined) : own;
}
/** What the server has of these. It keeps no empty line. */
const atServerOf = (all: readonly Known[]): Part[] => all.filter((one) => one.stored || !one.isOwn || words(one.part)).map(atServer);

/** Gives each part that was just sent the form from the answer. The server joins what several people change in one box, so
 * the answer can hold more than this person sent: `before` gives what was known of such a box, and only what they wrote
 * in it gets its form from there. */
function withForms(all: readonly Known[], answer: readonly Part[], before: (at: number) => Known | undefined): Known[] {
  const isNew = (one: Known) => one.isOwn && !one.stored;
  // Whatever came back as it was sent is that one, and not another part with the same words.
  const exact = new Set(all.filter((one) => isNew(one) && answer.some((other) => isSame(one.part, other))));
  const found = pairs(all, answer, (one, other) => (isNew(one) && !exact.has(one) ? isFormOf(one.part, other) : isKnown(one, other)));
  return all.map((one, at) => {
    const form = found[at] === undefined ? undefined : answer[found[at]];
    if (!form || !isNew(one)) return one;
    const was = before(at);
    if (!was || !isJoined(one.part) || !hasSameLine(one.part, form)) return { ...one, stored: form };
    return { ...one, stored: form.copy(Fragment.from(atServerOf(sentIn(inOf(was), childrenOf(one.part), childrenOf(form))))) };
  });
}

/** What is known after these parts were sent and this answer came. */
function sentIn(old: readonly Known[], sent: readonly Part[], answer: readonly Part[]): Known[] {
  const found = pairs(old, sent, (one, part) => isSame(one.part, part));
  const kept = new Map(found.map((at, was) => [at, old[was]]));
  // A part in the place of one other is that one, written on. An empty line beside it counts for nothing.
  const from = new Map(
    hunks(found, sent.length).flatMap(({ a, b, c, d }) => {
      const written = sent.slice(c, d).flatMap((part, at) => (part.type.name === "paragraph" && !words(part) ? [] : [c + at]));
      return b - a === 1 && written.length === 1 ? [[written[0]!, old[a]] as const] : [];
    }),
  );
  return withForms(sent.map((part, at) => kept.get(at) ?? { part, isOwn: true }), answer, (at) => from.get(at));
}

/** These parts with other ones in the place of what changed. */
const exchanged = (parts: readonly Part[], changes: readonly Change[]): Part[] => {
  const all = [...parts];
  for (const { from, to, parts, inside } of changes.toReversed()) all.splice(from, to - from, ...(inside ? [withInside(all[from]!, (own) => exchanged(own, inside))] : parts));
  return all;
};
const withInside = (part: Part, change: (own: readonly Part[]) => Part[]): Part => part.copy(Fragment.from(change(childrenOf(part))));
/** What both had in common before, and these changes in it. */
type Common = { old: Range; inside?: readonly Common[] };
function known(old: readonly Known[], changes: readonly Common[]): Known[] {
  const all = [...old];
  for (const { old, inside } of changes.toSorted((one, two) => two.old.from - one.old.from)) {
    const one = all[old.from];
    let by = old.by;
    if (one && inside) {
      const its = known(inOf(one), inside);
      by = [{ isOwn: one.isOwn, part: one.part.copy(Fragment.from(its.map(({ part }) => part))), stored: atServer(one).copy(Fragment.from(atServerOf(its))) }];
    }
    all.splice(old.from, old.to - old.from, ...by);
  }
  return all;
}

/** What changes on the screen if the person takes the words of the other one. */
export const taking = ({ from, to, old, theirs, inside }: Clash): Change => ({ from, to, old, parts: theirs, ...(inside && { inside: [taking(inside)] }) });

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
    // If there are as many as before, each stands for the one that was there.
    if (b - a === d - c) for (; a < b; a++, c++) all.push({ a, b: a + 1, c, d: c + 1 });
    else all.push({ a, b, c, d });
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

  /** `shown` can have empty lines beside what the server has. */
  constructor(version: number, theirs: readonly Part[], shown = theirs) {
    this.#version = version;
    this.#theirs = theirs;
    const its = new Set(theirs);
    this.#old = shown.map((part) => ({ part, isOwn: !its.has(part) }));
  }

  /** The version that `left` counts from. */
  get version(): number {
    return this.#version;
  }

  /** The server has a newer version, by someone else, or another value in the same one. */
  heard(version: number, theirs: readonly Part[]): void {
    if (version < this.#version) return;
    this.#version = version;
    this.#theirs = theirs;
  }

  /** The server saved what stood here when `look` was asked, and has this now. */
  saved(sent: readonly Part[], version: number, theirs: readonly Part[]): void {
    this.#old = sentIn(this.#old, sent, theirs);
    if (version >= this.#version) [this.#version, this.#theirs] = [version, theirs];
  }

  /** Whether what was sent stands there, though no answer said so: all that is new in it, and nothing that it took away. */
  isThere(sent: readonly Part[], theirs: readonly Part[]): boolean {
    const gone = pairs(this.#old, sent, (one, part) => isSame(one.part, part)).flatMap((at, was) => (at === undefined ? [this.#old[was]!] : []));
    const now = sentIn(this.#old, sent, theirs);
    return now.every((one) => !one.isOwn || one.stored || !words(one.part)) && !gone.some((one) => theirs.some((part) => isKnown(one, part)));
  }

  /** What this person wrote and the server does not have. */
  unsaved(mine: readonly Part[]): Part[] {
    const kept = new Set(pairs(this.#old, mine, (one, part) => isSame(one.part, part)));
    return mine.filter((part, at) => !kept.has(at) && !!words(part));
  }

  /** Whether someone wrote here since the last save. */
  isTouched(mine: readonly Part[]): boolean {
    // The server keeps no empty line, so one that came or went is nothing to save.
    const [old, now] = [this.#old.filter(({ part }) => !isLine(part)), mine.filter((part) => !isLine(part))];
    return now.length !== old.length || now.some((part, at) => !isSame(part, old[at]!.part));
  }

  /** These changes stand on the screen now, or the person chose between both. */
  shown(changes: readonly (Change | Clash)[]): void {
    const own = (change: Change | Clash): Common => ({ old: change.old, ...(change.inside && { inside: [change.inside].flat().map(own) }) });
    this.#old = known(this.#old, changes.map(own));
  }

  /** The same for what is in one part, if it is joined and nobody changed its first line. */
  #inside(old: Known, mine: Part, theirs: Part): { changes: Change[]; clashes: Clash[] } | undefined {
    if (![mine, theirs].every(isJoined) || !hasSameLine(old.part, mine) || !hasSameLine(atServer(old), theirs)) return undefined;
    const inner = new Follow(0, childrenOf(theirs));
    inner.#old = inOf(old);
    const { changes, clashes } = inner.look(childrenOf(mine));
    return changes.length || clashes.length ? { changes, clashes } : undefined;
  }

  /** What to send, what of the others can be laid in, and where both changed the same part. While there is a clash,
   * nobody may send `left`: it has only the words of this person. */
  look(mine: readonly Part[]): { left: Left[]; changes: Change[]; clashes: Clash[] } {
    const [old, theirs] = [this.#old, this.#theirs];
    const toTheirs = pairs(old, theirs, isKnown);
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
      const at = a + own.reduce((sum, one) => (one.b <= a ? sum + one.d - one.c - (one.b - one.a) : sum), 0);
      const [start, end] = [met[0], met.at(-1)];
      const place = start && end ? { from: start.c - Math.max(0, start.a - a), to: end.d + Math.max(0, b - end.b) } : { from: at, to: at + b - a };
      const here = mine.slice(place.from, place.to);
      const inner = b - a === 1 && come.length === 1 && here.length === 1 ? this.#inside(old[a]!, here[0]!, come[0]!) : undefined;
      const [clash] = inner?.clashes ?? [];
      if (clash) {
        const { before, mine, theirs } = clash;
        clashes.push({ before, mine, theirs, ...place, old: range, inside: clash });
        continue;
      }
      if (!met.length || inner) {
        changes.push({ ...place, parts: come, old: range, ...(inner && { inside: inner.changes }) });
        continue;
      }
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
    /** What came in, together with what this person wrote in the same part. */
    const lay = (change: Change) => {
      const [now] = change.inside ? exchanged([mine[change.from]!], [{ ...change, from: 0, to: 1 }]) : [];
      for (const part of change.parts) {
        add(numbers.get(part)!);
        if (now && !now.eq(part)) left[left.length - 1] = { was: last, node: now.toJSON() as JSONContent };
      }
    };
    for (let at = 0; at <= mine.length; at++) {
      // Several can stand at one place: something that came in, and then a part that is another one now.
      const here = changes.filter(({ from }) => from === at);
      for (const change of here) lay(change);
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
