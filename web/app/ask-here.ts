import type { Space } from "../client/space.ts";

/** The box for a question under the open page. Only a page that takes questions has one. */
export const ASK = "ask-here";
export const takesQuestions = (): boolean => document.getElementById(ASK) !== null;

/** Puts these words into the box under this page, and the keyboard with them. Nobody is asked before a person sends it. */
export function askHere({ words }: Space, page: string, question: string): void {
  words.type(page, "question", question);
  const box = document.getElementById(ASK);
  box?.focus();
  box?.scrollIntoView({ block: "center" });
}
