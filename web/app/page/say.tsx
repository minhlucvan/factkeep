import { useEffect, useRef, type KeyboardEvent, type RefObject } from "react";

import { Sign } from "../../design/signs.tsx";
import { useAtNames } from "../at-names.tsx";
import { useWords } from "../using.tsx";
import { isAgent, nameOf } from "../words.ts";
import { mentionsIn } from "../threads.ts";

/** The sign of a person or an agent beside what they said. */
export const Face = ({ who }: { who: string }) => (
  <span className={isAgent(who) ? "av a" : "av"} aria-hidden="true">
    {isAgent(who) ? <Sign name="agent" /> : nameOf(who).slice(0, 1)}
  </span>
);

type Own = { id: string; box: string; name: string; hint: string; me: string; who: readonly string[]; own?: RefObject<HTMLInputElement | null>; /** Whether it gets the keyboard at once. */ takes?: boolean; onSend: (words: string, mentions: string[]) => Promise<boolean> };

/** One line to write a comment in. Enter sends it, and an `@` lists whom one can ask. What stands in it stays until it was
 * sent, also on another page. */
export function Say({ id, box, name, hint, me, who, own, takes = false, onSend }: Own) {
  const [words, setWords] = useWords(id, box);
  const mine = useRef<HTMLInputElement>(null);
  const input = own ?? mine;
  const names = useAtNames({ words, setWords, who, input });
  useEffect(() => {
    if (takes) input.current?.focus();
  }, [takes, input]);
  const send = async () => {
    const said = words.trim();
    if (said && (await onSend(said, mentionsIn(said, who, names.chosen.current)))) {
      setWords("");
      names.chosen.current.clear();
    }
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (names.onKeyDown(event) || event.key !== "Enter" || event.nativeEvent.isComposing) return;
    event.preventDefault();
    void send();
  };
  return (
    <div className="cw">
      <Face who={me} />
      <input
        ref={input}
        aria-label={name}
        placeholder={hint}
        maxLength={10000}
        autoComplete="off"
        data-unsent=""
        {...names.field}
        value={words}
        onChange={({ target }) => names.onType(target)}
        onKeyDown={onKeyDown}
      />
      {names.shown}
    </div>
  );
}
