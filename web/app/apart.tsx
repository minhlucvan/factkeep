import type { ReactNode } from "react";

/** Words of a script that goes from right to left. */
export const isTurned = (words: string): boolean => /[\u0590-\u08ff\ufb1d-\ufefc]/.test(words);

/** Words of ours and of others in one line. Those that go from right to left must not turn what stands beside them. All
 * else becomes one piece of text, so that the letters stand as close as in the design. */
export function inOneLine(parts: readonly (string | { own: string })[]): ReactNode[] {
  const pieces: ReactNode[] = [];
  for (const [at, part] of parts.entries()) {
    const words = typeof part === "string" ? part : part.own;
    const last = pieces.at(-1);
    if (typeof part !== "string" && isTurned(words)) pieces.push(<bdi key={at}>{words}</bdi>);
    else if (typeof last === "string") pieces[pieces.length - 1] = last + words;
    else pieces.push(words);
  }
  return pieces;
}
