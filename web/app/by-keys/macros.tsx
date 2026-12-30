import { useState } from "react";

import { Button, SignButton } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { letterWrong, wordsOf, type Line, type Macro } from "./macros.ts";

/** What is recorded or played now, small and at the edge. */
export function Running({ line, does, onEnd }: { line: Line | undefined; does: string; onEnd: () => void }) {
  const isPlaying = does !== "Recording";
  return (
    <div id="macro" role="status" data-plays={isPlaying ? "" : undefined}>
      <i aria-hidden="true" />
      <b>{does}</b>
      {line && <bdi>{wordsOf(line)}</bdi>}
      <button type="button" onMouseDown={(event) => event.preventDefault()} onClick={onEnd}>
        {isPlaying ? <kbd>Esc</kbd> : ["Q", "R"].map((key) => <kbd key={key}>{key}</kbd>)}
        {isPlaying ? "Stop" : "Done"}
      </button>
    </div>
  );
}

/** All macros of this person, each with its letter and its lines. */
export function Macros({ all, onKeep, onClose }: { all: readonly Macro[]; onKeep: (all: readonly Macro[]) => void; onClose: () => void }) {
  const change = (at: number, macro: Macro | undefined) => onKeep(macro ? all.with(at, macro) : all.toSpliced(at, 1));
  return (
    <Dialog name="Macros" isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      {all.length === 0 && (
        <p className="soft">
          <kbd>Q</kbd> <kbd>R</kbd> records what you do, and ends it.
        </p>
      )}
      <ul id="macros">
        {all.map((macro, at) => (
          <One key={at} macro={macro} wrong={(letter) => letterWrong(letter, all, at)} onChange={(macro) => change(at, macro)} />
        )).reverse()}
      </ul>
    </Dialog>
  );
}

function One({ macro, wrong, onChange }: { macro: Macro; wrong: (letter: string) => string | undefined; onChange: (macro: Macro | undefined) => void }) {
  const [letter, setLetter] = useState(macro.letter ?? "");
  const why = wrong(letter);
  const { lines } = macro;
  const write = (words: string) => {
    // Whoever types another letter means that one.
    const letter = [...words].at(-1)?.toLowerCase() ?? "";
    setLetter(letter);
    if (wrong(letter) === undefined) onChange({ lines, ...(letter && { letter }) });
  };
  return (
    <li>
      <header>
        <kbd>Q</kbd>
        <input aria-label="Letter that plays it" aria-invalid={why !== undefined} placeholder="Letter" autoComplete="off" value={letter.toUpperCase()} onChange={({ target }) => write(target.value)} />
        <Button onClick={() => onChange(undefined)}>Delete</Button>
      </header>
      {why && <p role="alert">{why}</p>}
      <ol>
        {lines.map((line, at) => (
          <li key={at}>
            <bdi>{wordsOf(line)}</bdi>
            <SignButton sign="close" name={`Take out “${wordsOf(line)}”`} onClick={() => onChange(lines.length === 1 ? undefined : { ...macro, lines: lines.toSpliced(at, 1) })} />
          </li>
        ))}
      </ol>
    </li>
  );
}
