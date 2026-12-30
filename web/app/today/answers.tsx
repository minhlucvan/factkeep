import { useEffect, useRef, type MouseEvent, type ReactNode } from "react";

import { holding } from "../holding.ts";
import { useCommands } from "../keys.ts";
import { useTelling } from "../using.tsx";

/** The answers stand below the text, and the letters on them do the same. Whoever writes only writes. */
/** The answers stand below the text, and letters do the same. Whoever writes only writes. A click on the one before may have
 * been a double one, and its second half belongs to no button that came in its place. */
export function Answers({ does = {}, children }: { does?: Parameters<typeof useCommands>[0]; children: ReactNode }) {
  useCommands(does);
  const stop = (event: MouseEvent) => {
    if (!holding.isTooSoon(event.nativeEvent)) return;
    event.preventDefault();
    event.stopPropagation();
  };
  return (
    <div className="review-answers" onClickCapture={stop}>
      {children}
    </div>
  );
}

export function Note({ label, hint, words, type, onSend, onStop, isFirst = false }: { label: string; hint: string; words: string; type: (words: string) => void; onSend: () => void; /** Leaves the words where they are. */ onStop?: () => void; isFirst?: boolean }) {
  const { say } = useTelling();
  const box = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    if (isFirst) box.current?.focus();
  }, [isFirst]);
  return (
    <textarea
      ref={box}
      rows={2}
      aria-label={label}
      placeholder={hint}
      value={words}
      onChange={({ target }) => type(target.value)}
      onKeyDown={(event) => {
        if (event.key === "Escape" && onStop && !event.nativeEvent.isComposing) {
          event.preventDefault();
          onStop();
          document.querySelector<HTMLElement>("[data-open] h1")?.focus();
          return words.trim() ? say({ says: "Not sent yet. Your words stay here" }) : undefined;
        }
        if (event.key !== "Enter" || !(event.metaKey || event.ctrlKey) || event.nativeEvent.isComposing) return;
        event.preventDefault();
        onSend();
      }}
    />
  );
}

/** What stands there now, and what would stand there. `isValue` writes it large, as one value. */
export function Change({ name, was, now, isValue = false }: { name: string | undefined; was: string | undefined; now: string | undefined; isValue?: boolean }) {
  const look = isValue ? "value" : undefined;
  return (
    <div className="change" role="group" aria-label={name ?? "The text"}>
      {name && (
        <h2>
          <bdi>{name}</bdi>
        </h2>
      )}
      <div>
        <small>Now</small>
        <bdi className={look}>{was ?? <span className="soft">Nothing</span>}</bdi>
      </div>
      <div>
        <small>New</small>
        <bdi className={look}>{now ?? <span className="soft">It goes away</span>}</bdi>
      </div>
    </div>
  );
}
