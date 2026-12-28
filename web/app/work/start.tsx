import { useRef, useState } from "react";

import type { Followed } from "../../client/shapes.ts";
import { OneLine } from "../../design/one-line.tsx";
import { FOLLOWABLE, folderAddress, runsOf, stepsOf } from "../questions.ts";
import { useGoing } from "../using.tsx";
import { useDoing } from "./doing.ts";

/** So long the title of a page may be. */
const MOST = 200;

/** Asks what the work is about, in one line, starts it, and goes to its page. `at` is the button that opened it. */
export function StartWork({ page, title, at, isOpen, onClose }: { page: string; title: string; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void }) {
  const { act } = useDoing([stepsOf(page), runsOf(page), FOLLOWABLE]);
  const { go } = useGoing();
  const start = async (line: string) => {
    const made = await act<"run.follow", Followed>("run.follow", { key: page, line });
    onClose();
    go(folderAddress(made.page.key));
  };
  return <OneLine name={`It follows ${title}`} hint="What is it? For example: Release 14" most={MOST} at={at} isOpen={isOpen} onClose={onClose} onSend={start} />;
}

/** "Start", for whoever may write. */
export function Start({ page, title, isNamed = false }: { page: string; title: string; isNamed?: boolean }) {
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <button ref={button} type="button" className="main" aria-label={isNamed ? `Start ${title}` : undefined} aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Start
      </button>
      <StartWork page={page} title={title} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} />
    </>
  );
}
