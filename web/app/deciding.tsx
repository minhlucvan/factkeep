import { useEffect, useRef, useState, type FormEvent } from "react";

import type { Reviewed } from "../client/shapes.ts";
import { Refusal } from "../client/wire.ts";
import { useSpace, useTelling, useWords } from "./using.tsx";
import { whyOf } from "./words.ts";

/** What a person reads stays there when a newer version comes, because a yes is for what was shown. The same version told
 * again may replace it. */
export function whatIsShown<One extends { version: number }>(before: One | undefined, now: One | undefined): { shown: One | undefined; isOlder: boolean } {
  if (!before || !now || before.version === now.version) return { shown: now ?? before, isOlder: false };
  return { shown: before, isOlder: true };
}

/** What a person writes in the box below something, if it is no question to an agent. `quote` has the words that a
 * comment is about, and `send` says whether it worked. */
export type Pen = { what: "no" | "comment"; quote?: string; send: (words: string) => Promise<boolean>; onEnd: () => void };

const SAYS = {
  no: { name: "What is wrong?", hint: "What is wrong? Whoever wrote it reads this, and can mend it", empty: "Say what is wrong first, so that someone can mend it.", act: "Say no" },
  comment: { name: "Comment on all of it", hint: "Write your comment", empty: "Write your comment first.", act: "Save the comment" },
};

/** The box for a no or a comment. What stands in it stays until it is sent, also on another page. */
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
        <button type="button" className="line" onClick={onEnd}>
          Cancel
        </button>
      </form>
    </>
  );
}

/** Whether the server said that something changed meanwhile. If no answer came, nobody told the person of anything new. */
export const isMoved = (why: unknown): boolean => why instanceof Refusal && why.status === 409;

type Deciding = {
  /** Sends it, says so, and gives whether it worked. */
  act: (path: string, body: unknown, says: string, onMoved?: () => void, onDone?: (answer: unknown) => void) => Promise<boolean>;
  /** Yes to the version whose words were shown. */
  approve: () => Promise<boolean>;
  /** Opens the box for what is wrong. */
  refuse: () => void;
  /** Says no without a word, where nobody has to know what is wrong. */
  refuseNow: () => Promise<boolean>;
  /** Opens the box, for words that go with `body` to `path`. */
  begin: (what: Pen["what"], more: { quote?: string; at?: unknown }, path: string, body: object, says: string) => void;
  pen: Pen | undefined;
};

/** Yes, no and a comment to one version, the same wherever they stand. `again` are the questions that get another answer
 * by it. */
export function useDeciding(key: string, review: Reviewed | undefined, again: readonly string[]): Deciding {
  const space = useSpace();
  const { tell, say } = useTelling();
  const [pen, setPen] = useState<Pen>();
  const act: Deciding["act"] = async (path, body, says, onMoved, onDone) => {
    try {
      const done = await space.act<{ problem?: string } | null>(path, body, again);
      // It counts all the same, so nobody sends it again.
      if (done?.problem) tell(done.problem);
      else say({ says });
      onDone?.(done);
      return true;
    } catch (error) {
      tell(whyOf(error));
      if (isMoved(error)) onMoved?.();
      return false;
    }
  };
  const about = review && { key, version: review.version, shown: review.shown };
  // The words can be sent long after the box opened, and what is said to have moved then counts anew.
  const newest = useRef(about);
  useEffect(() => {
    newest.current = about;
  });
  /** A no or a comment is about the version that stood there when the person began with it. */
  const begin: Deciding["begin"] = (what, more, path, body, says) => {
    let aim = about;
    const send = (words: string) => {
      const to = aim ?? newest.current;
      // The server said that something came meanwhile. Whoever sends it again after that means what stands there now.
      return to ? act(path, { ...to, ...body, words }, says, () => (aim = undefined)) : Promise.resolve(false);
    };
    setPen({ what, ...(more.quote && { quote: more.quote }), send, onEnd: () => setPen(undefined) });
  };
  const refuse = () => begin("no", {}, "/api/decide", { act: "refuse" }, "You said no.");
  const approve = async () => about !== undefined && (await act("/api/decide", { ...about, act: "approve", words: "" }, "You said yes."));
  const refuseNow = async () => about !== undefined && (await act("/api/decide", { ...about, act: "refuse", words: "" }, "You said no."));
  return { act, approve, refuse, refuseNow, begin, pen };
}
