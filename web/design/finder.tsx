import { Dialog as Base } from "@base-ui/react/dialog";
import type { KeyboardEvent, ReactNode } from "react";

type Own = {
  name: string;
  hint: string;
  isOpen: boolean;
  onOpen: (isOpen: boolean) => void;
  words: string;
  onWords: (words: string) => void;
  /** What was found: links and buttons, the best one first. One with `data-careful` does more than open something. */
  children: ReactNode;
};

/** A box above everything, to look for something from anywhere. The arrow keys go through what it found, and Enter in the
 * box opens the first. If that one is careful, Enter only goes to it, and the next Enter does it. When it closes, the keyboard is back where it was. */
export function Finder({ name, hint, isOpen, onOpen, words, onWords, children }: Own) {
  const move = (event: KeyboardEvent<HTMLElement>) => {
    const all = [...event.currentTarget.querySelectorAll<HTMLElement>("input, a, button")];
    const at = all.findIndex((one) => one === event.target);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key];
    if (at < 0 || event.nativeEvent.isComposing) return;
    if (to !== undefined) {
      event.preventDefault();
      all[(to + all.length) % all.length]?.focus();
    } else if (event.key === "Enter" && at === 0) {
      const first = all[1];
      if (first?.dataset["careful"] === undefined) return first?.click();
      // Else the same press would do it already.
      event.preventDefault();
      first.focus();
    } else if (event.key === "Enter" && event.repeat && all[at]?.dataset["careful"] !== undefined) {
      // A key that is held down is one press.
      event.preventDefault();
    }
  };
  return (
    <Base.Root open={isOpen} onOpenChange={onOpen}>
      <Base.Portal>
        <Base.Backdrop className="behind" />
        <Base.Popup className="finder" aria-label={name} onKeyDown={move}>
          <input type="search" autoComplete="off" value={words} placeholder={hint} aria-label={name} onChange={(event) => onWords(event.target.value)} />
          <div className="inside">{children}</div>
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
