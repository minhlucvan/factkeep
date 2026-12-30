import { COMMANDS } from "../commands.ts";
import { capsOf } from "../key-names.ts";

/** Two that belong together share one place. */
const TWO: Readonly<Record<string, readonly string[]>> = { down: ["↑", "↓"], right: ["←", "→"] };

/** What stands on the keys of a command. */
export function Caps({ of }: { of: string }) {
  const keys = COMMANDS.find(({ id }) => id === of)?.keys;
  if (!keys) return null;
  // Of two ways, the one with letters is the one that belongs to it.
  const shown = TWO[of] ?? capsOf(keys.find((key) => key.length === 3 && key[1] === " ") ?? keys[0]!);
  return (
    <span className="caps">
      {shown.map((cap) => (
        <kbd key={cap}>{cap}</kbd>
      ))}
    </span>
  );
}
