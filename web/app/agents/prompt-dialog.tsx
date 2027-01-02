import { useRef, useState } from "react";

import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { WITH, withOfProgram } from "./one-click.ts";

/** The prompt that a window program gets, and whether the app of this Mac opened it. */
export type PromptShown = {
  text: string;
  program: "claude-code" | "cowork" | "codex" | "another";
  desktop: boolean;
  opened: boolean;
  /** A plain sentence from the desktop app when it could not open the program. */
  failed?: string;
};

const programName = (program: PromptShown["program"]): string => (program === "claude-code" ? "Claude Code" : program === "cowork" ? "Claude Cowork" : program === "codex" ? "Codex" : "its program");
const makerOf = (program: PromptShown["program"]): string => WITH[withOfProgram(program)].maker;
const worksOf = (program: PromptShown["program"]): string => (program === "claude-code" || program === "cowork" ? "Claude" : program === "codex" ? "Codex" : "It");

/** Copies the prompt, and selects the words if the browser does not allow it. The words of the status line come back. */
export async function copyPrompt(text: string, write: (text: string) => Promise<void>, select: () => void): Promise<string> {
  try {
    await write(text);
    return "The prompt is copied.";
  } catch {
    select();
    return "The browser did not allow it. The prompt is selected: copy it yourself.";
  }
}

/** The prompt of a window agent: the whole text, Copy prompt, and where what it reads goes. */
export function PromptBody({ shown, onAgain, onClose }: { shown: PromptShown; onAgain?: () => void; onClose: () => void }) {
  const holder = useRef<HTMLParagraphElement>(null);
  const [said, setSaid] = useState("");
  const name = programName(shown.program);
  const copy = async () => {
    setSaid(
      await copyPrompt(
        shown.text,
        (text) => navigator.clipboard.writeText(text),
        () => {
          if (holder.current) getSelection()?.selectAllChildren(holder.current);
        },
      ),
    );
  };
  return (
    <>
      <p className="soft">{shown.opened ? `${name} on this Mac opens with this prompt. You can also copy it.` : `Copy the prompt, then paste it into ${name}.`}</p>
      {shown.failed && <p role="alert">{shown.failed}</p>}
      <p ref={holder} className="paste" tabIndex={0} role="group" aria-label="The prompt">
        {shown.text}
      </p>
      <p className="soft">{`${worksOf(shown.program)} works while its window is open. What it reads goes to ${makerOf(shown.program)}, not to DeepSeek.`}</p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy prompt
        </Button>
        {onAgain && <Button onClick={onAgain}>Try again</Button>}
        <Button kind="quiet" onClick={onClose}>
          Close
        </Button>
      </div>
      <p role="status" className="soft">
        {said}
      </p>
    </>
  );
}

/** The dialog of a prompt in a browser, or beside the program that the app opened. */
export function PromptDialog({ shown, onAgain, onClose }: { shown: PromptShown; onAgain?: () => void; onClose: () => void }) {
  const title = shown.program === "another" ? "The prompt" : `Open ${programName(shown.program)}`;
  return (
    <Dialog name={title} isOpen onOpen={(isOpen) => { if (!isOpen) onClose(); }}>
      <PromptBody shown={shown} {...(onAgain && { onAgain })} onClose={onClose} />
    </Dialog>
  );
}
