import type { Page } from "../../client/shapes.ts";
import { UNTITLED } from "../../design/title.tsx";
import { hasWords, partsOf } from "../folder/index.tsx";

/** Whether nobody has written a title or a text yet. */
export const isBlank = ({ title, doc }: Pick<Page, "title" | "doc">): boolean => doc !== undefined && ["", UNTITLED].includes(title.trim()) && !hasWords(partsOf(doc, title));
