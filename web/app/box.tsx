import { useRef, type ReactNode } from "react";

import type { Agents } from "../client/shapes.ts";
import { Button } from "../design/button.tsx";
import { useAtNames } from "./at-names.tsx";
import { AGENTS } from "./questions.ts";
import { useAnswer } from "./using.tsx";
import "./box.css";

type Own = { words: string; onWords: (words: string) => void; examples: readonly string[]; why: string; isSending: boolean; note?: ReactNode; onSend: () => void };

/** The one box in which a person says what they need: words, Send, and examples to begin with. It asks for no agent, and who
 * wants a certain one begins with `@` and its name. What stands before the colon of an example is on its button. */
export function Box({ words, onWords, examples, why, isSending, note, onSend }: Own) {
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
          aria-label="What do you need?"
          aria-invalid={why !== "" || undefined}
          placeholder="Say it in your own words. One page, or a bigger job."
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
      {why ? <p role="alert">{why}</p> : note && <p className="soft">{note}</p>}
      <div className="examples">
        {examples.map((one) => (
          <button
            key={one}
            type="button"
            disabled={words.trim() !== "" && !examples.includes(words)}
            onClick={() => {
              onWords(one);
              field.current?.focus();
            }}
          >
            {one.split(":")[0]}
          </button>
        ))}
      </div>
    </form>
  );
}
