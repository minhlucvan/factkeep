import { Popover } from "@base-ui/react/popover";
import { useRef, useState, type KeyboardEvent } from "react";

import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Look } from "./tile.tsx";

export type Choice = { id: string; name: string; says?: string; sign?: SignName; look?: Look; isChosen?: boolean };

/** One of many things, at the button in `at`, with a line to look for it. The arrow keys go through what is there, and
 * Enter in the line takes the first. What `onChoose` throws stands below the line. */
export function Choosing({ name, hint, at, isOpen, onClose, words, onWords, all, onChoose }: { name: string; hint: string; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void; words: string; onWords: (words: string) => void; all: readonly Choice[]; onChoose: (id: string) => Promise<void> }) {
  const [why, setWhy] = useState("");
  const isSending = useRef(false);
  const box = useRef<HTMLInputElement>(null);
  const choose = async (id: string) => {
    if (isSending.current) return;
    isSending.current = true;
    try {
      await onChoose(id);
    } catch (error) {
      setWhy(error instanceof Error ? error.message : "This did not work.");
    }
    isSending.current = false;
  };
  const move = (event: KeyboardEvent<HTMLElement>) => {
    const lines = [...event.currentTarget.querySelectorAll<HTMLElement>("input, button")];
    const now = lines.findIndex((one) => one === event.target);
    const to = { ArrowDown: now + 1, ArrowUp: now - 1 }[event.key];
    if (now < 0 || event.nativeEvent.isComposing) return;
    if (to !== undefined) {
      event.preventDefault();
      lines[(to + lines.length) % lines.length]?.focus();
    } else if (event.key === "Enter" && now === 0) {
      event.preventDefault();
      lines[1]?.click();
    }
  };
  return (
    <Popover.Root open={isOpen} onOpenChange={(now) => !now && onClose()}>
      <Popover.Portal>
        <Popover.Positioner anchor={at} sideOffset={4} align="start" collisionPadding={8} className="above">
          <Popover.Popup className="menu" initialFocus={box} finalFocus={() => at()} onKeyDown={move}>
            <input
              ref={box}
              type="text"
              aria-label={hint}
              placeholder={hint}
              autoComplete="off"
              value={words}
              onChange={(event) => {
                onWords(event.target.value);
                setWhy("");
              }}
            />
            <Popover.Title render={<h3 />}>{name}</Popover.Title>
            {why && <p role="alert">{why}</p>}
            {all.map((one) => (
              <button key={one.id} type="button" aria-pressed={one.isChosen ?? false} onClick={() => void choose(one.id)}>
                {one.look && <Tile look={one.look} />}
                {one.sign && <Sign name={one.sign} />}
                <span>
                  {one.name}
                  {one.says && <small>{one.says}</small>}
                </span>
                {one.isChosen && (
                  <span className="on">
                    <Sign name="check" />
                  </span>
                )}
              </button>
            ))}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}
