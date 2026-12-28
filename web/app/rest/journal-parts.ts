import type { Journal } from "../../client/shapes.ts";
import { goesOn } from "../journal/index.tsx";
import { useParts as useAll } from "../parts.ts";
import { journalOf } from "../questions.ts";

/** So many parts more are read at most, only to know the whole number of what one folder brought. */
const FOR_THE_NUMBER = 10;

/** The journal in parts, the newest first. */
export const useParts = (by: string | null) => useAll<Journal>((next) => journalOf(by, next), (parts, wanted) => goesOn(parts) && parts.length < wanted + FOR_THE_NUMBER);
