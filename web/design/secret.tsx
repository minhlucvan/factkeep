import { useRef, useState } from "react";

import { Box } from "./box.tsx";
import { Button } from "./button.tsx";

/** A key, which nobody can see again. */
export function Secret({ name = "Your key", words, onDone }: { name?: string; words: string; onDone: () => void }) {
  const holder = useRef<HTMLInputElement>(null);
  const [said, setSaid] = useState("");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(words);
      setSaid("The key is copied.");
    } catch {
      holder.current?.select();
      setSaid("The browser did not allow it. The key is selected: copy it yourself.");
    }
  };
  return (
    <>
      <Box ref={holder} name={name} isNameSeen={false} readOnly value={words} onFocus={(event) => event.target.select()} />
      <p role="status" className="soft">
        {said}
      </p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy the key
        </Button>
        <Button onClick={onDone}>I have it</Button>
      </div>
    </>
  );
}
