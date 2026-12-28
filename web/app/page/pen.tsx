import { useEffect, useRef, type FormEvent } from "react";

import { useTelling, useWords } from "../using.tsx";
import { Press } from "./above.tsx";

/** What a person writes in the box at the end of a page, if it is no question to an agent. `quote` has the words that a
 * comment is about, and `send` says whether it worked. */
export type Pen = { what: "no" | "comment"; quote?: string; send: (words: string) => Promise<boolean>; onEnd: () => void };

const SAYS = {
  no: { name: "What is wrong?", hint: "What is wrong? Whoever wrote it reads this, and can mend it", empty: "Say what is wrong first, so that someone can mend it.", act: "Say no" },
  comment: { name: "Comment on all of it", hint: "Write your comment", empty: "Write your comment first.", act: "Save the comment" },
};

/** The box at the end of the page for a no or a comment. What stands in it stays until it is sent, also on another page. */
export function PenBox({ pageKey, pen: { what, quote, send, onEnd } }: { pageKey: string; pen: Pen }) {
  const [words, setWords] = useWords(pageKey, what);
  const { tell } = useTelling();
  const box = useRef<HTMLInputElement>(null);
  const isBusy = useRef(false);
  useEffect(() => {
    box.current?.focus({ preventScroll: true });
    box.current?.scrollIntoView({ block: "center" });
  }, [what, quote]);
  const says = SAYS[what];
  const name = quote ? "Comment on these words" : says.name;
  const go = async (event: FormEvent) => {
    event.preventDefault();
    if (isBusy.current) return;
    if (!words.trim()) {
      box.current?.focus();
      return tell(says.empty);
    }
    isBusy.current = true;
    if (await send(words)) {
      setWords("");
      onEnd();
    }
    isBusy.current = false;
  };
  return (
    <>
      {quote && (
        <blockquote>
          <bdi>{quote}</bdi>
        </blockquote>
      )}
      <form onSubmit={(event) => void go(event)}>
        <input ref={box} aria-label={name} placeholder={says.hint} maxLength={10000} value={words} onChange={(event) => setWords(event.target.value)} />
        <button type="submit" className="line">
          {says.act}
        </button>
        <Press onClick={onEnd}>Cancel</Press>
      </form>
    </>
  );
}
