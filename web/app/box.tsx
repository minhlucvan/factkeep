import { useRef } from "react";

import type { Agents } from "../client/shapes.ts";
import { Button } from "../design/button.tsx";
import { useAtNames } from "./at-names.tsx";
import { AGENTS } from "./questions.ts";
import { useAnswer } from "./using.tsx";
import "./box.css";

type Own = { /** What it asks for, and what stands in it while it is empty. */ name?: string; hint?: string; words: string; onWords: (words: string) => void; why: string; isSending: boolean; onSend: () => void };

/** The one box in which a person says what they need: words and Send. It asks for no agent, and who
 * wants a certain one begins with `@` and its name. */
export function Box({ name = "What do you need?", hint = "Say it in your own words. One page, or a bigger job.", words, onWords, why, isSending, onSend }: Own) {
  const field = useRef<HTMLTextAreaElement>(null);
  const { value } = useAnswer<Agents>(AGENTS);
  const who = (value?.agents ?? []).filter(({ stands }) => stands !== "out").map(({ agent }) => agent);
  const names = useAtNames({ words, setWords: onWords, who, input: field, isFirst: true });
  return (
    <form
      className="need"
      onSubmit={(event) => {
        event.preventDefault();
        onSend();
      }}
    >
      <div className="need-box">
        <textarea
          ref={field}
          rows={3}
          aria-label={name}
          aria-invalid={why !== "" || undefined}
          placeholder={hint}
          value={words}
          {...names.field}
          onChange={({ target }) => names.onType(target)}
          onKeyDown={(event) => {
            if (names.onKeyDown(event) || event.key !== "Enter" || !(event.metaKey || event.ctrlKey) || event.nativeEvent.isComposing) return;
            event.preventDefault();
            onSend();
          }}
        />
        {names.shown}
        <div className="goes">
          <Button kind="main" isSubmit disabled={isSending}>
            Send
          </Button>
        </div>
      </div>
      {why && <p role="alert">{why}</p>}
    </form>
  );
}
