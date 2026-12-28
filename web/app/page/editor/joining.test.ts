import type { JSONContent } from "@tiptap/core";
import type { Node as Part } from "@tiptap/pm/model";
import { EditorState, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { came, cameIn } from "./came.ts";
import { Follow, type Left } from "./follow.ts";
import cases from "./joining.json";
import { isOpenAt, flip, opened } from "./opened.ts";
import { schema, wordsOf } from "./schema.ts";
import { Writing, type Stored } from "./writing.ts";

type Case = { what: string; before: JSONContent[]; mine: JSONContent[]; theirs: JSONContent[]; joined?: JSONContent[]; clashes?: { before: JSONContent[]; mine: JSONContent[]; theirs: JSONContent[] }[] };
const read = (all: JSONContent[]): Part[] => all.map((one) => schema.nodeFromJSON(one));
const said = (all: readonly Part[]) => all.map((part) => part.toJSON() as unknown);
/** What the server makes of what is sent. */
const stored = (theirs: readonly Part[], left: readonly Left[]) => left.map((one) => ("same" in one ? theirs[one.same]! : schema.nodeFromJSON(one.node)));

for (const { what, before, mine, theirs, joined, clashes } of cases as Case[]) {
  test(`as the server joins: ${what}`, () => {
    const follow = new Follow(1, read(before));
    follow.heard(2, read(theirs));
    const found = follow.look(read(mine));
    expect(found.clashes.map((clash) => [clash.before, clash.mine, clash.theirs].map(said))).toEqual((clashes ?? []).map((clash) => [clash.before, clash.mine, clash.theirs].map((all) => said(read(all)))));
    if (joined) expect(said(stored(read(theirs), found.left))).toEqual(said(read(joined)));
  });
}

const p = (words: string): JSONContent => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const opens = (...words: string[]): JSONContent => ({ type: "toggle", attrs: { word: "note", tone: null, fold: "closed", next: null }, content: [{ type: "boxTitle", content: [{ type: "text", text: "Hours" }] }, ...words.map(p)] });
const page = (version: number, ...content: JSONContent[]): Stored => ({ version, title: "Tea", doc: { type: "doc", content } });

/** A text on a screen, and a server that waits until it is told to answer. */
function screen(...content: JSONContent[]) {
  const sent: Left[][] = [];
  let server = page(1, ...content);
  const waits: (() => void)[] = [];
  const writing = new Writing(
    server,
    {
      save: (_, left) => {
        sent.push(left);
        const theirs = read(server.doc.content!);
        server = page(server.version + 1, ...(said(stored(theirs, left)) as JSONContent[]));
        return Promise.resolve(server);
      },
      read: () => Promise.resolve(server),
    },
    (_, run) => void waits.push(run),
  );
  let state = EditorState.create({ schema, doc: writing.doc, plugins: [opened(() => false), came] });
  writing.show({
    get state() {
      return state;
    },
    composing: false,
    dispatch: (tr) => {
      state = state.apply(tr);
    },
  });
  return {
    writing,
    sent,
    get state() {
      return state;
    },
    types(words: string, behind: string) {
      let at = -1;
      state.doc.descendants((node, place) => void (node.text === behind && (at = place + behind.length)));
      if (at < 0) throw new Error(`no ${behind}`);
      const { tr } = state;
      state = state.apply(tr.insertText(words, at).setSelection(TextSelection.create(tr.doc, at + words.length)));
      writing.changed();
    },
    open(at: number) {
      flip(at)(state, (tr) => (state = state.apply(tr)));
    },
    others(...content: JSONContent[]) {
      server = page(server.version + 1, ...content);
      writing.heard(server);
    },
    async time() {
      for (const run of waits.splice(0)) run();
      for (let turn = 0; turn < 5; turn++) await Promise.resolve();
    },
  };
}
const inside = ({ state }: { state: EditorState }) => wordsOf(state.doc).trim().split("\n").join("|");

test("what others write in a part that is open comes in beside the cursor, and it stays open", async () => {
  const at = screen(opens("One", "Two"), p("End"));
  at.open(0);
  at.types("!", "Two");
  at.others(opens("One more", "Two"), p("End"));
  await at.time();
  await at.time();
  expect(inside(at)).toBe("Hours|One more|Two!|End");
  expect(at.writing.told).toMatchObject({ is: "saved" });
  expect(at.state.selection.$from.parent.textContent).toBe("Two!");
  expect(at.state.selection.$from.parentOffset).toBe(4);
  expect(isOpenAt(at.state, 0)).toBe(true);
  expect(at.sent.at(-1)).toHaveLength(2);
});

test("a part that nobody writes in stays open too", () => {
  const at = screen(opens("One", "Two"), p("End"));
  at.open(0);
  at.others(opens("One", "Two", "Three"), p("End"));
  expect(inside(at)).toBe("Hours|One|Two|Three|End");
  expect(isOpenAt(at.state, 0)).toBe(true);
});

test("a change deep in the page comes in at its place, and what I did not touch is not written anew", async () => {
  const deep = (...words: string[]) => [p("Top"), p("Next"), opens("One", ...words), p("End")];
  const at = screen(...deep("Two", "Three"));
  at.types("!", "End");
  at.others(...deep("Two", "Between", "Three more"));
  await at.time();
  // Only what came is marked, and each mark is around a whole part.
  expect(cameIn(at.state).map(({ from, to }) => [at.state.doc.nodeAt(from)?.textContent, at.state.doc.nodeAt(from)?.nodeSize === to - from])).toEqual([["Between", true], ["Three more", true]]);
  await at.time();
  expect(said(at.state.doc.content.content)).toEqual(said(read([...deep("Two", "Between", "Three more").slice(0, 3), p("End!")])));
  expect(at.sent.at(-1)!.map((one) => ("same" in one ? one.same : "new"))).toEqual([0, 1, 2, "new"]);
});

for (const whose of ["mine", "theirs"] as const) {
  test(`choosing ${whose} in a part that opens keeps all else that the other wrote in it`, async () => {
    const at = screen(opens("One", "Two", "Three"));
    at.types(" mine", "One");
    at.types(" too", "Three");
    at.others(opens("One theirs", "Two theirs", "Three theirs"));
    const asked = () => [at.writing.told.clash?.mine, at.writing.told.clash?.theirs].map((parts) => parts?.map(wordsOf));
    expect(asked()).toEqual([["One mine"], ["One theirs"]]);
    at.writing.choose(whose);
    expect(asked()).toEqual([["Three too"], ["Three theirs"]]);
    at.writing.choose(whose);
    await at.time();
    const wanted = whose === "mine" ? "Hours|One mine|Two theirs|Three too" : "Hours|One theirs|Two theirs|Three theirs";
    expect([inside(at), at.writing.told.is, at.writing.told.clash]).toEqual([wanted, "saved", undefined]);
  });
}

test("no word is lost in a part, whoever changes what in it", () => {
  let now = 11;
  const below = (most: number) => (now = (now * 48271) % 2147483647) % most;
  let [clashed, joined] = [0, 0];
  for (let turn = 0; turn < 2_000; turn++) {
    let made = 0;
    const change = (all: readonly string[], who: string) => {
      const next = [...all];
      for (let times = below(5); times > 0; times--) next.splice(below(next.length + 1), below(2), ...(below(3) ? [`${who}${turn}-${made++}`] : []));
      return next;
    };
    const old = Array.from({ length: 1 + below(5) }, (_, at) => `o${at}`);
    const [mine, theirs] = [change(old, "m"), change(old, "t")];
    const why = JSON.stringify({ old, mine, theirs });
    const follow = new Follow(1, read([p("Top"), opens(...old)]));
    const own = read([p("Top"), opens(...mine)]);
    follow.heard(2, read([p("Top"), opens(...theirs)]));
    const { left, clashes } = follow.look(own);
    const words = stored(read([p("Top"), opens(...theirs)]), left).map(wordsOf).join("\n").split("\n");
    const asked = clashes.flatMap(({ theirs }) => theirs.map(wordsOf).join("\n").split("\n"));
    for (const word of mine) if (word.startsWith("m")) expect(words, why).toContain(word);
    if (clashes.length) {
      clashed++;
      // Only what both changed is asked about, and not the whole part.
      expect(asked, why).not.toContain("Hours");
      continue;
    }
    joined++;
    for (const word of theirs) if (word.startsWith("t")) expect(words, why).toContain(word);
    for (const word of old) if (mine.includes(word) && theirs.includes(word)) expect(words, why).toContain(word);
    // The screen says what is sent.
    follow.shown(follow.look(own).changes);
    expect(follow.look(stored(read([p("Top"), opens(...theirs)]), left)).changes, why).toEqual([]);
  }
  expect([clashed > 100, joined > 500], `${clashed} and ${joined}`).toEqual([true, true]);
});
