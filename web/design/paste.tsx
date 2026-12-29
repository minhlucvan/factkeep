import { useRef, useState } from "react";

import { Button } from "./button.tsx";

/** A text that a person takes to another program. `name` says what it is, and `to` which program. */
export function Paste({ text, name, to = "Claude Code" }: { text: string; name: string; to?: string }) {
  const words = useRef<HTMLParagraphElement>(null);
  const [said, setSaid] = useState("");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setSaid(`It is copied. Paste it into ${to}.`);
    } catch {
      if (words.current) getSelection()?.selectAllChildren(words.current);
      setSaid("The browser did not allow it. The text is selected: copy it yourself.");
    }
  };
  return (
    <>
      <p ref={words} className="paste" tabIndex={0} role="group" aria-label={name}>
        {text}
      </p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy the text
        </Button>
      </div>
      <p role="status" className="soft">
        {said}
      </p>
    </>
  );
}
