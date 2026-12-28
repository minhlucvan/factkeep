import type { Node as Part } from "@tiptap/pm/model";
import { expect, test } from "vitest";

import { Follow, type Left } from "./follow.ts";
import { schema } from "./schema.ts";

const part = (words: string): Part => schema.nodes["paragraph"]!.create(null, words ? schema.text(words) : null);
const parts = (words: string): Part[] => (words ? words.split("|").map(part) : []);
const said = (all: readonly Part[]) => all.map(({ textContent }) => textContent).join("|");
/** What the server has after a save. It drops empty lines and spaces at the end, as Markdown does. */
const stored = (theirs: readonly Part[], left: readonly Left[]) =>
  left.map((one) => ("same" in one ? theirs[one.same]!.textContent : schema.nodeFromJSON(one.node).textContent.trim())).filter(Boolean).join("|");
const laidIn = (follow: Follow, mine: string) => {
  const all = parts(mine);
  for (const { from, to, parts: theirs } of follow.look(all).changes.toReversed()) all.splice(from, to - from, ...theirs);
  return said(all);
};

test("only what was touched is sent, and a part that moved keeps its number", () => {
  const follow = new Follow(1, parts("a|b|c"));
  expect(follow.look(parts("a|b|c")).left).toEqual([{ same: 0 }, { same: 1 }, { same: 2 }]);
  expect(follow.look(parts("a|x|c")).left).toEqual([{ same: 0 }, { was: 1, node: part("x").toJSON() }, { same: 2 }]);
  expect(follow.look(parts("c|a|b")).left).toEqual([{ same: 2 }, { same: 0 }, { same: 1 }]);
  expect(follow.isTouched(parts("a|b|c"))).toBe(false);
  expect(follow.isTouched(parts("a|b"))).toBe(true);
});

test("a save that is only mine changes nothing on the screen", () => {
  const follow = new Follow(1, parts("a|b"));
  const sent = parts("a |new||b");
  const { left } = follow.look(sent);
  const now = stored(parts("a|b"), left);
  expect(now).toBe("a|new|b");
  follow.saved(sent, 2, parts(now));
  // The space at the end stays, because the next word comes behind it.
  expect(follow.look(sent).changes).toEqual([]);
  expect(follow.isTouched(sent)).toBe(false);
  expect(follow.look(parts("a |new||b!")).left.filter((one) => "same" in one)).toEqual([{ same: 0 }, { same: 1 }]);
});

test("a change of someone else is sent along before it is shown", () => {
  const follow = new Follow(1, parts("a|b|c"));
  follow.heard(2, parts("a|b|c2|d"));
  const { left, changes, clashes } = follow.look(parts("a1|b|c"));
  expect(stored(parts("a|b|c2|d"), left)).toBe("a1|b|c2|d");
  expect(changes).toHaveLength(1);
  expect(clashes).toEqual([]);
  expect(laidIn(follow, "a1|b|c")).toBe("a1|b|c2|d");
  follow.shown(changes);
  expect(follow.look(parts("a1|b|c2|d")).changes).toEqual([]);
  expect(follow.isTouched(parts("a|b|c2|d"))).toBe(false);
});

test("both changed the same part: nobody's words are chosen", () => {
  const follow = new Follow(1, parts("a|b"));
  follow.heard(2, parts("a2|b"));
  const { clashes, changes } = follow.look(parts("a1|b"));
  expect(changes).toEqual([]);
  expect(clashes.map(({ before, mine, theirs }) => [before, mine, theirs].map(said))).toEqual([["a", "a1", "a2"]]);
  follow.shown(clashes);
  const { left, clashes: none } = follow.look(parts("a1|b"));
  expect([none, stored(parts("a2|b"), left)]).toEqual([[], "a1|b"]);
});

test("older news say nothing", () => {
  const follow = new Follow(3, parts("a"));
  follow.heard(2, parts("b"));
  expect(follow.look(parts("a")).changes).toEqual([]);
});

/** Numbers that look random and are the same each time. */
function dice(seed: number) {
  let now = seed;
  return (below: number) => (now = (now * 48271) % 2147483647) % below;
}

test("no word is lost, whoever changes what", () => {
  const below = dice(7);
  let clashed = 0;
  let joined = 0;
  for (let turn = 0; turn < 5_000; turn++) {
    let made = 0;
    const change = (all: readonly string[], who: string) => {
      const now = [...all];
      for (let times = below(4); times > 0; times--) {
        const at = below(now.length + 1);
        now.splice(at, below(2), ...(below(3) ? [`${who}${turn}-${made++}`] : []));
      }
      return now;
    };
    const old = Array.from({ length: below(7) }, (_, at) => (below(4) ? `o${at}` : "again"));
    const [mine, theirs] = [change(old, "m"), change(old, "t")];
    const follow = new Follow(1, old.map(part));
    follow.heard(2, theirs.map(part));
    const { left, clashes, changes } = follow.look(mine.map(part));
    const why = JSON.stringify({ old, mine, theirs });
    const server = stored(theirs.map(part), left).split("|");
    const shown = laidIn(follow, mine.join("|")).split("|");
    const open = clashes.flatMap((clash) => clash.theirs.map(({ textContent }) => textContent));
    // What each of the two wrote stands there, or the person is asked about it.
    for (const word of mine) if (word.startsWith("m")) expect(server, why).toContain(word);
    for (const word of theirs) if (word.startsWith("t")) expect([...server, ...open], why).toContain(word);
    // The screen says what is sent.
    if (mine.length) expect(shown, why).toEqual(server);
    if (clashes.length) clashed++;
    else if (changes.length && follow.isTouched(mine.map(part))) joined++;
    // What nobody took away is there.
    if (!clashes.length) for (const word of old) if (word !== "again" && mine.includes(word) && theirs.includes(word)) expect(server, why).toContain(word);
  }
  expect(clashed).toBeGreaterThan(300);
  expect(joined).toBeGreaterThan(300);
});

test("another colour of a box is a change of someone else, also if I wrote the box", () => {
  const box = (word: string) => schema.nodeFromJSON({ type: "callout", attrs: { word, tone: null, fold: null, next: "wrap" }, content: [part("a").toJSON()] });
  const follow = new Follow(1, []);
  follow.saved([box("note|grey")], 2, [box("note|grey")]);
  follow.heard(3, [box("note|red")]);
  expect(follow.look([box("note|grey")]).changes.map(({ parts }) => parts[0]?.attrs["word"])).toEqual(["note|red"]);
});

test("the answer to my own save can hold a change of someone else in the same box", () => {
  const link = (href: string) => schema.nodes["paragraph"]!.create(null, schema.text("Pay here", [schema.marks["link"]!.create({ href, title: "" })]));
  const box = (...inside: Part[]) => schema.nodes["toggle"]!.create(null, [schema.nodes["boxTitle"]!.create(null, schema.text("More")), ...inside]);
  const follow = new Follow(1, [box(link("https://good.example"), part("a"))]);
  // I wrote with a space at the end, which the server does not keep, and someone else changed only where the link leads.
  const mine = [box(link("https://good.example"), part("a and b "))];
  follow.saved(mine, 3, [box(link("https://bad.example"), part("a and b"))]);
  const { changes, clashes } = follow.look(mine);
  expect(clashes).toEqual([]);
  expect(changes.map(({ inside }) => inside?.map(({ from, to, parts }) => [from, to, parts[0]!.eq(link("https://bad.example"))]))).toEqual([[[1, 2, true]]]);
  follow.shown(changes);
  expect(follow.look([box(link("https://bad.example"), part("a and b "))]).changes).toEqual([]);
  expect(follow.isTouched([box(link("https://bad.example"), part("a and b "))])).toBe(false);
});

test("an empty line of mine below a box hides no change of someone else in it", () => {
  const box = (...words: string[]) => schema.nodes["toggle"]!.create(null, [schema.nodes["boxTitle"]!.create(null, schema.text("More")), ...words.map(part)]);
  const follow = new Follow(1, [box("a", "b")]);
  const mine = [box("a", "b, and mine"), part("")];
  follow.saved(mine, 3, [box("theirs", "b, and mine")]);
  const { changes, clashes } = follow.look(mine);
  expect(clashes).toEqual([]);
  expect(JSON.stringify(changes)).toContain("theirs");
});

test("a part of mine is found again by all that it holds, before another one with the same words", () => {
  const link = (href: string) => schema.nodes["paragraph"]!.create(null, schema.text("here", [schema.marks["link"]!.create({ href, title: "" })]));
  const [mine, theirs] = [link("https://good.example"), link("https://bad.example")];
  const follow = new Follow(1, [part("a")]);
  follow.saved([part("a"), mine], 3, [part("a"), theirs, mine]);
  const all = [part("a"), mine];
  for (const { from, to, parts } of follow.look(all).changes.toReversed()) all.splice(from, to - from, ...parts);
  expect(all.map((one) => one.firstChild!.marks[0]?.attrs["href"])).toEqual([undefined, "https://bad.example", "https://good.example"]);
});
