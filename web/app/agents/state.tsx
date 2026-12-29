import { tokensOf, type Harnessed, type Stand } from "../harness/index.ts";

const LIGHT = { work: "", ready: "", stopping: " waits", closing: " waits", stopped: " red", itself: " red", off: " grey", away: " grey", never: " grey" } as const satisfies Record<Stand["is"], string>;

/** How an agent stands, with its light. The words say all of it. */
export const State = ({ stand: { is, words } }: { stand: Stand }) => (
  <span className="how-it-is">
    <i className={`light${LIGHT[is]}`} aria-hidden="true" />
    {words}
  </span>
);

/** The tokens of today, with a line that fills up to the limit. */
export function Tokens({ line }: { line: Harnessed }) {
  const { words, part, isSpent } = tokensOf(line.work.uses);
  return (
    <>
      {words}
      {part !== undefined && (
        <span className="use" aria-hidden="true">
          <i className={isSpent ? "full" : undefined} style={{ width: `${part}%` }} />
        </span>
      )}
    </>
  );
}
