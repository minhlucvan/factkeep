import type { JSONContent } from "@tiptap/core";
import { EditorState, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { putLink } from "./acts.ts";
import { Follow } from "./follow.ts";
import { asLinks, asWords, linkTo } from "./links.ts";
import { schema, wordsOf } from "./schema.ts";
import { slash } from "./slash.ts";
import { typed } from "./typed.ts";

const t = (text: string, ...looks: string[]): JSONContent => ({ type: "text", text, ...(looks.length && { marks: looks.map((type) => ({ type })) }) });
const p = (...content: JSONContent[]): JSONContent => ({ type: "paragraph", content });
const doc = (...content: JSONContent[]): JSONContent => ({ type: "doc", content });
const read = (one: JSONContent, links?: object) => schema.nodeFromJSON(asLinks(one, links as never));
const open = (one: JSONContent) => {
  const state = EditorState.create({ doc: read(one) });
  return state.apply(state.tr.setSelection(TextSelection.atEnd(state.doc)));
};

test("a link is drawn with its words, and goes back as it was written", () => {
  for (const [words, shown] of [["See [[teas/zhu|Zhu]] now", "See Zhu now"], ["[[Zhu#Water#Hot]]", "Zhu › Water › Hot"], ["[[#Water]][[Zhu]]", "WaterZhu"], ["[[Zhu| ]]", "Zhu"]] as const) {
    const one = doc(p(t(words)));
    const drawn = read(one);
    drawn.check();
    expect([wordsOf(drawn.firstChild!), asWords(drawn.firstChild!.toJSON())]).toEqual([shown, p(t(words))]);
  }
});

test("looks, tables and lists around a link stay", () => {
  const cell = { type: "tableHeader", attrs: { side: null }, content: [p(t("a "), t("[[Zhu]] b", "bold"))] };
  const one = doc({ type: "table", content: [{ type: "tableRow", content: [cell] }] });
  const drawn = read(one);
  expect(wordsOf(drawn)).toBe("a Zhu b");
  expect(asWords(drawn.toJSON())).toEqual(one);
});

test("what is no link stays as it is written", () => {
  for (const one of [doc(p(t("![[Zhu]] [Zhu] [[]] [[a[b]]"))), doc(p(t("[[Zhu]]", "code"))), doc({ type: "codeBlock", attrs: { language: "" }, content: [t("[[Zhu]]")] })]) {
    expect(read(one).toJSON()).toEqual(schema.nodeFromJSON(one).toJSON());
  }
  // Someone wrote `\[\[Zhu]]`, and only the server knows it.
  expect(wordsOf(read(doc(p(t("[[Zhu]] [[Assam]] [[constructor]]"))), { "[[Assam]]": {} }))).toBe("[[Zhu]] Assam [[constructor]]");
});

test("the words of a title cannot end the link", () => {
  expect([linkTo("teas/zhu", "Zhu"), linkTo("teas/zhu", "a]] | [[b\n c"), linkTo("zhu", "zhu"), linkTo("zhu", "[]")]).toEqual(["[[teas/zhu|Zhu]]", "[[teas/zhu|a b c]]", "[[zhu]]", "[[zhu]]"]);
});

test("an @ asks for a page, but not within a word or behind a space", () => {
  const asked = (words: string) => slash(open(doc(p(t(words)))));
  expect(asked("See @zh")).toEqual({ sign: "@", from: 5, to: 8, query: "zh" });
  expect(asked("@")).toMatchObject({ sign: "@", query: "" });
  expect(asked("/quo te")).toMatchObject({ sign: "/", query: "quo te" });
  for (const words of ["me@tea", "@zhu ", "@a@b", "@zhu, please"]) expect(asked(words)?.query, words).not.toBe("");
  expect(["me@tea", "@zhu ", "@a@b"].map(asked)).toEqual([undefined, undefined, undefined]);
});

/// Scenario: web-pages: Two brackets ask for a page
test("two brackets ask for a page as an @ does, and a title with spaces too", () => {
  const asked = (words: string) => slash(open(doc(p(t(words)))));
  expect(asked("See [[red ku")).toEqual({ sign: "[[", from: 5, to: 13, query: "red ku" });
  expect(asked("([[")).toMatchObject({ sign: "[[", from: 2, query: "" });
  expect(["![[red", "[[Zhu]] and", "[[Zhu]", "[red", "[[Zhu|words"].map(asked)).toEqual(Array(5).fill(undefined));
  const state = open(doc(p(t("See [[zh"))));
  let now = state;
  expect(putLink("[[teas/zhu|Zhu]]", slash(state)!)(state, (tr) => (now = state.apply(tr)))).toBe(true);
  expect(wordsOf(now.doc)).toBe("See Zhu ");
});

test("the chosen page stands where the sign was, and one can write on", () => {
  const state = open(doc(p(t("See "), t("@zh", "bold"))));
  let now = state;
  const asked = slash(state)!;
  expect(putLink("[[teas/zhu|Zhu]]", asked)(state, (tr) => (now = state.apply(tr)))).toBe(true);
  expect(wordsOf(now.doc)).toBe("See Zhu ");
  expect(now.selection.from).toBe(now.doc.content.size - 1);
  expect(asWords(now.doc.toJSON())).toEqual(doc(p(t("See "), t("[[teas/zhu|Zhu]] ", "bold"))));
  // The person wrote on while the page was made.
  const later = state.apply(state.tr.insertText("u"));
  const moved = later.apply(later.tr.insertText("Oh. ", 1));
  expect([putLink("[[x]]", asked)(moved), putLink("[[x]]", { ...asked, to: 900 })(state)]).toEqual([false, false]);
});

test("a link that is typed becomes one with its last sign", () => {
  const state = open(doc(p(t("![[a]] See [[Zhu]"))));
  const now = state.apply(state.tr.insertText("]"));
  expect(wordsOf(now.apply(typed(now)!).doc)).toBe("![[a]] See Zhu");
  const half = open(doc(p(t("[[Zhu]", "bold"))));
  const bold = half.apply(half.tr.insertText("]"));
  expect(typed(bold)!.doc.firstChild!.firstChild!.marks.map(({ type }) => type.name)).toEqual(["bold"]);
  const picture = open(doc(p(t("![[a]]"))));
  expect(typed(picture)).toBeNull();
});

test("a link somewhere else is a change, also when its words are the same", () => {
  const parts = (words: string) => read(doc(p(t(words)))).content.content.slice();
  const follow = new Follow(1, parts("old"));
  const mine = parts("[[a|Tea]]");
  // The same page written with a space at its end is no change of someone else.
  follow.saved(mine, 2, read(doc(p(t("[[a|Tea]] ")))).content.content.slice());
  expect(follow.look(mine).changes).toEqual([]);
  follow.heard(3, parts("[[b|Tea]]"));
  expect(follow.look(mine).changes).toHaveLength(1);
});
