import type { EditorState, Transaction } from "@tiptap/pm/state";

import { insert, kindOf, turnInto, type BlockName, type Kind } from "./acts.ts";

/** Signs at the beginning of a paragraph that make a part, as in Markdown. */
const PARTS: readonly [RegExp, Kind | "line"][] = [
  [/^# $/, "h1"],
  [/^## $/, "h2"],
  [/^### $/, "h3"],
  [/^[-*+] $/, "bullets"],
  [/^1[.)] $/, "numbers"],
  [/^\[ ?\] $/, "todo"],
  [/^> $/, "quote"],
  [/^```$/, "code"],
  [/^---$/, "line"],
];
/** Signs around words that give them a look. */
const LOOKS: readonly [RegExp, string][] = [
  [/(?:^|[\s(])(\*\*)([^\s*](?:[^*]*[^\s*])?)\*\*$/, "bold"],
  [/(?:^|[\s(])(\*)([^\s*](?:[^*]*[^\s*])?)\*$/, "italic"],
  [/(?:^|[\s(])(~~)([^\s~](?:[^~]*[^\s~])?)~~$/, "strike"],
  [/(?:^|[\s(])(`)([^`]+)`$/, "code"],
];
const LISTS: readonly (BlockName | undefined)[] = ["bullets", "numbers", "todo"];

/** What the signs before the cursor mean, right after the last one was typed. Nothing if they are only signs. */
export function typed(state: EditorState): Transaction | null {
  const { $from, empty } = state.selection;
  if (!empty || !$from.parent.isTextblock || $from.parent.type.spec.code || $from.marks().some(({ type }) => type.name === "code")) return null;
  const before = $from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc");
  const kind = kindOf(state);
  const block = PARTS.find(([signs]) => signs.test(before))?.[1];
  // In a list, only the signs of another list mean something.
  if (block && block !== kind && (kind === "text" || (kind === "callout" && $from.parent.type.name === "paragraph") || (LISTS.includes(kind) && LISTS.includes(block)))) return part(state, block, $from.start());
  const [, link] = /(?:^|[^!])(\[\[[^[\]\n]+\]\])$/.exec(before) ?? [];
  if (link) return state.tr.replaceWith($from.pos - link.length, $from.pos, state.schema.nodes["mention"]!.create({ text: link }, null, $from.marks()));
  for (const [signs, name] of LOOKS) {
    const [, sign = "", words = ""] = signs.exec(before) ?? [];
    const mark = state.schema.marks[name];
    if (!words || !mark) continue;
    const end = $from.pos;
    const start = end - words.length - 2 * sign.length;
    const { tr } = state;
    tr.delete(end - sign.length, end).delete(start, start + sign.length);
    return tr.addMark(start, start + words.length, mark.create()).removeStoredMark(mark);
  }
  return null;
}

/** Takes the signs away and makes the part, as one act. Words that stand behind the cursor stay in it. */
function part(state: EditorState, block: Kind | "line", from: number): Transaction | null {
  const { $from } = state.selection;
  const hasMore = $from.parentOffset < $from.parent.content.size;
  if (block === "line" && hasMore) return null;
  let made: Transaction | null = null;
  if (block === "line") insert(block, { from, to: $from.pos })(state, (tr) => (made = tr));
  else {
    const bare = state.apply(state.tr.delete(from, $from.pos));
    turnInto(block)(bare, (tr) => {
      const both = state.tr.delete(from, $from.pos);
      for (const step of tr.steps) both.step(step);
      made = both.setSelection(tr.selection.map(both.doc, both.mapping.slice(both.mapping.maps.length)));
    });
  }
  return made;
}
