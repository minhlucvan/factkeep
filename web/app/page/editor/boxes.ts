import { isColor, type Color } from "../../../design/tile.tsx";

/** What a box has besides its words. `word` stands in the page as it is written, also one that nobody here knows. `next` is
 * what stands between the title and the words right below it. The server gives them, in `crates/review/src/editor.rs`. */
export type Boxed = { word: string; tone: Color | null; fold: "open" | "closed" | null; next: "wrap" | "break" | null };

/** A new one as the design has it: a grey ground for a box, and none for a part that opens. */
export const NEW: Record<"callout" | "toggle", Boxed> = {
  callout: { word: "note|grey", tone: "grey", fold: null, next: "wrap" },
  toggle: { word: "note", tone: null, fold: "closed", next: "wrap" },
};

/** The word of a box with this colour behind it, in the place of the one that it had. */
export const colored = (word: string, color: Color): string => [...word.split("|").filter((part, at) => at === 0 || !isColor(part.trim())), color].join("|");
