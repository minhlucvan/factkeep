import { useEffect, useEffectEvent, useState } from "react";

/** What was just done, and the way back if there is one. */
export type Said = {
  says: string;
  undo?: () => void;
  /** The part of the app that decides takes back by itself, so the key for that belongs to it. */
  isOwnUndo?: boolean;
  /** What stands on the keys that did it. */
  keys?: readonly string[];
  /** Something else that helps. */
  more?: { name: string; does: () => void };
  /** For less than a whole sentence. */
  stays?: number;
};

/** How long it stands there. Whatever it offers has a place of its own too, such as the trash. */
const STAYS = 6_000;

/** One sentence at the top, above the bar and no text, about what was just done. It has to be on the page before it has words, or a screen reader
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

function Words({ said: { says, undo, keys, more, stays = STAYS }, onEnd }: { said: Said; onEnd: () => void }) {
  // Nothing goes away under the mouse, or while the keyboard is on it.
  const [isHeld, setHeld] = useState(false);
  const end = useEffectEvent(onEnd);
  useEffect(() => {
    if (isHeld) return;
    const timer = setTimeout(() => end(), stays);
    return () => clearTimeout(timer);
  }, [isHeld, stays]);
  return (
    <p onPointerEnter={() => setHeld(true)} onPointerLeave={() => setHeld(false)} onFocus={() => setHeld(true)} onBlur={() => setHeld(false)}>
      {keys && (
        <span className="caps">
          {keys.map((cap, at) => (
            <kbd key={at}>{cap}</kbd>
          ))}
        </span>
      )}
      <span>{says}</span>
      {more && (
        <button
          type="button"
          onClick={() => {
            onEnd();
            more.does();
          }}
        >
          {more.name}
        </button>
      )}
      {undo && (
        <button
          type="button"
          onClick={() => {
            onEnd();
            undo();
          }}
        >
          Take back
        </button>
      )}
    </p>
  );
}
