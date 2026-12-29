import { useState } from "react";

import { SignButton } from "./button.tsx";

/** Looks for words in what stands below. It is a sign until somebody needs it, and stays open while words are in it. */
export function FindHere({ name, words, onWords }: { name: string; words: string; onWords: (words: string) => void }) {
  const [isOpen, setOpen] = useState(false);
  if (!isOpen && !words) return <SignButton sign="find" name={name} onClick={() => setOpen(true)} />;
  return (
    <input
      type="search"
      className="find-here"
      autoFocus={isOpen}
      value={words}
      placeholder={name}
      aria-label={name}
      onChange={(event) => onWords(event.target.value)}
      onBlur={() => setOpen(false)}
      onKeyDown={(event) => {
        if (event.key !== "Escape") return;
        event.stopPropagation();
        onWords("");
        setOpen(false);
      }}
    />
  );
}
