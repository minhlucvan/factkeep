import type { Mark, Node as Part } from "@tiptap/pm/model";
import type { EditorState } from "@tiptap/pm/state";

/** A value of another page, or a link, and where it begins. It can be both. */
export type Here = { from: number; cite?: number; link?: string };

function whatIs(part: Part | null, from: number): Here | undefined {
  if (!part) return undefined;
  if (part.type.name === "mention") return { from, link: String(part.attrs["text"]) };
  const one = (name: string): Mark | undefined => part.marks.find(({ type }) => type.name === name);
  const [value, link] = [one("value"), one("link")];
  if (!value && !link) return undefined;
  return { from, ...(value && { cite: Number(value.attrs["cite"]) }), ...(link && { link: String(link.attrs["href"]) }) };
}

/** What stands at this place, or ends or begins there. */
export function hereAt({ doc }: EditorState, at: number): Here | undefined {
  const $at = doc.resolve(at);
  if (!$at.parent.inlineContent) return undefined;
  const start = at - $at.textOffset;
  // Inside of a text both are the same.
  if ($at.textOffset) return whatIs($at.parent.child($at.index()), start);
  return whatIs($at.nodeAfter, at) ?? whatIs($at.nodeBefore, at - ($at.nodeBefore?.nodeSize ?? 0));
}
export const hereIn = (state: EditorState): Here | undefined => (state.selection.empty ? hereAt(state, state.selection.from) : undefined);
