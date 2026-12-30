import { codeIn } from "../task-says.ts";

/** What someone wrote, with its code marked. It is never more than text. */
export function Written({ words }: { words: string }) {
  return <bdi>{codeIn(words).map((part, at) => (typeof part === "string" ? part : <code key={at}>{part.code}</code>))}</bdi>;
}
