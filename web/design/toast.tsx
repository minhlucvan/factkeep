import { useEffect, useEffectEvent, useState } from "react";

/** What was just done, and the way back if there is one. */
export type Said = { says: string; undo?: () => void };

/** How long it stands there. Whatever it offers has a place of its own too, such as the trash. */
const STAYS = 6_000;

/** One sentence at the bottom about what was just done. It has to be on the page before it has words, or a screen reader
 * does not say them. Give a new `said` for each sentence, also if the words are the same. */
export function Toast({ said, onEnd }: { said: Said | undefined; onEnd: () => void }) {
  const [turn, setTurn] = useState({ said, count: 0 });
  if (turn.said !== said) setTurn({ said, count: turn.count + 1 });
  return (
    <div className="toast" role="status">
      {said && <Words key={turn.count} said={said} onEnd={onEnd} />}
    </div>
  );
}

function Words({ said: { says, undo }, onEnd }: { said: Said; onEnd: () => void }) {
  // Nothing goes away under the mouse, or while the keyboard is on it.
  const [isHeld, setHeld] = useState(false);
  const end = useEffectEvent(onEnd);
  useEffect(() => {
    if (isHeld) return;
    const timer = setTimeout(() => end(), STAYS);
    return () => clearTimeout(timer);
  }, [isHeld]);
  return (
    <p onPointerEnter={() => setHeld(true)} onPointerLeave={() => setHeld(false)} onFocus={() => setHeld(true)} onBlur={() => setHeld(false)}>
      <span>{says}</span>
      {undo && (
        <button
          type="button"
          onClick={() => {
            onEnd();
            undo();
          }}
        >
          Undo
        </button>
      )}
    </p>
  );
}
