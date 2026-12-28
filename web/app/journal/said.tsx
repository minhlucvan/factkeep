import type { Look } from "../../design/tile.tsx";
import { inOneLine } from "../apart.tsx";
import type { JournalRow, Words } from "./entries.ts";

export const TONES = { Did: "grey", Learned: "green", "Not sure": "yellow" } as const satisfies Record<JournalRow["kind"], Look["tone"]>;

export function Said({ words }: { words: Words }) {
  return inOneLine(words);
}
