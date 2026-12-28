import { EditorState, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { hereIn } from "./here.ts";
import { schema } from "./schema.ts";

const text = (text: string, ...marks: object[]) => ({ type: "text", text, ...(marks.length && { marks }) });
const fact = { type: "value", attrs: { cite: 2, shown: "3.40", stored: "3.20" } };
const state = EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content: [{ type: "paragraph", content: [text("It is "), text("3.40", fact), text(" at "), { type: "mention", attrs: { text: "[[Milk]]" } }, text(" now")] }] }) });
const at = (place: number) => hereIn(state.apply(state.tr.setSelection(TextSelection.create(state.doc, place))));

test("a key opens the value or the link where the cursor is", () => {
  expect(at(3)).toBeUndefined();
  expect(at(7), "before its first letter").toEqual({ cite: 2, from: 7 });
  expect(at(9)).toEqual({ cite: 2, from: 7 });
  expect(at(11), "behind its last letter").toEqual({ cite: 2, from: 7 });
  expect(at(15), "before the link").toEqual({ link: "[[Milk]]", from: 15 });
  expect(at(16), "behind it").toEqual({ link: "[[Milk]]", from: 15 });
  expect(at(18)).toBeUndefined();
});
