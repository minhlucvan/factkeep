import { useEffect, useRef, useState, type FormEvent } from "react";

import type { Reviewed } from "../client/shapes.ts";
import { Refusal } from "../client/wire.ts";
import { useSpace, useTelling, useWords } from "./using.tsx";
import { whyOf } from "./words.ts";

/** What a person writes in the box for what is wrong. `send` says whether it worked. */
export type Pen = { send: (words: string) => Promise<boolean>; onEnd: () => void };

/** The box for a no. What stands in it stays until it is sent, also on another page. */
export function PenBox({ pageKey, pen: { send, onEnd } }: { pageKey: string; pen: Pen }) {
  const [words, setWords] = useWords(pageKey, "no");
  const { tell } = useTelling();
  const box = useRef<HTMLInputElement>(null);
  const isBusy = useRef(false);
  useEffect(() => {
    box.current?.focus({ preventScroll: true });
    box.current?.scrollIntoView({ block: "center" });
  }, []);
  const go = async (event: FormEvent) => {
    event.preventDefault();
    if (isBusy.current) return;
    if (!words.trim()) {
      box.current?.focus();
      return tell("Say what is wrong first, so that someone can mend it.");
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
      <form onSubmit={(event) => void go(event)}>
        <input ref={box} aria-label="What is wrong?" placeholder="What is wrong? Whoever wrote it reads this, and can mend it" maxLength={10000} value={words} onChange={(event) => setWords(event.target.value)} />
        <button type="submit" className="line">
          Say no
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
  act: (path: string, body: unknown, says: string, onMoved?: () => void) => Promise<boolean>;
  /** Yes to the version whose words were shown. */
  approve: () => Promise<boolean>;
  /** Opens the box for what is wrong. */
  refuse: () => void;
  pen: Pen | undefined;
};

/** Yes and no to one version, the same wherever they stand. `again` are the questions that get another answer
 * by it. */
export function useDeciding(key: string, review: Reviewed | undefined, again: readonly string[]): Deciding {
  const space = useSpace();
  const { tell, say } = useTelling();
  const [pen, setPen] = useState<Pen>();
  const act: Deciding["act"] = async (path, body, says, onMoved) => {
    try {
      const done = await space.act<{ problem?: string } | null>(path, body, again);
      // It counts all the same, so nobody sends it again.
      if (done?.problem) tell(done.problem);
      else say({ says });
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
  /** A no is about the version that stood there when the person began with it. */
  const refuse = () => {
    let aim = about;
    const send = (words: string) => {
      const to = aim ?? newest.current;
      // The server said that something came meanwhile. Whoever sends it again after that means what stands there now.
      return to ? act("/api/decide", { ...to, act: "refuse", words }, "You said no.", () => (aim = undefined)) : Promise.resolve(false);
    };
    setPen({ send, onEnd: () => setPen(undefined) });
  };
  const approve = async () => about !== undefined && (await act("/api/decide", { ...about, act: "approve", words: "" }, "You said yes."));
  return { act, approve, refuse, pen };
}
