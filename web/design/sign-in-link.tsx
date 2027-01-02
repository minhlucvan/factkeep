import { useRef, useState } from "react";

import { Box } from "./box.tsx";
import { Button } from "./button.tsx";
import { signInLinkOf } from "./sign-in-link.ts";

/** A link that signs a person in. It is shown once, and nobody can see it again. */
export function SignInLink({ name = "The sign-in link", from, words, onDone }: { name?: string; from: string; words: string; onDone: () => void }) {
  const holder = useRef<HTMLInputElement>(null);
  const [said, setSaid] = useState("");
  const link = signInLinkOf(from, words);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(link);
      setSaid("The link is copied.");
    } catch {
      holder.current?.select();
      setSaid("The browser did not allow it. The link is selected: copy it yourself.");
    }
  };
  return (
    <>
      <Box ref={holder} name={name} isNameSeen={false} readOnly value={link} onFocus={(event) => event.target.select()} />
      <p role="status" className="soft">
        {said}
      </p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy link
        </Button>
        <Button onClick={onDone}>Done</Button>
      </div>
    </>
  );
}
