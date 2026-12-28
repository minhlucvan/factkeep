import { Popover } from "@base-ui/react/popover";
import { useRef, useState } from "react";

/** A small menu with one line to write into, at the button in `at`, which has the keyboard again when it closes. Enter
 * sends the words. What `onSend` throws stands below them, and they stay until they are sent. */
export function OneLine({ name, hint, at, isOpen, onClose, onSend, before = "", most }: { name: string; hint: string; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void; onSend: (words: string) => Promise<void>; before?: string; most?: number }) {
  const [words, setWords] = useState(before);
  const [why, setWhy] = useState("");
  const isSending = useRef(false);
  const box = useRef<HTMLInputElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  /** What was sent can lead to another page, and then the keyboard stays there. */
  const goesBack = () => {
    const now = document.activeElement;
    return !now || now === document.body || popup.current?.contains(now) ? at() : false;
  };
  const send = async () => {
    if (!words.trim() || isSending.current) return;
    isSending.current = true;
    try {
      await onSend(words.trim());
      setWords(before);
    } catch (error) {
      setWhy(error instanceof Error ? error.message : "This did not work.");
    }
    isSending.current = false;
  };
  return (
    <Popover.Root open={isOpen} onOpenChange={(now) => !now && onClose()}>
      <Popover.Portal>
        <Popover.Positioner anchor={at} sideOffset={4} align="start" collisionPadding={8} className="above">
          <Popover.Popup className="menu" initialFocus={box} ref={popup} finalFocus={goesBack}>
            <input
              ref={box}
              type="text"
              aria-label={name}
              aria-invalid={why !== "" || undefined}
              placeholder={hint}
              autoComplete="off"
              maxLength={most}
              value={words}
              onChange={(event) => {
                setWords(event.target.value);
                setWhy("");
              }}
              onKeyDown={(event) => {
                if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
                event.preventDefault();
                void send();
              }}
            />
            <Popover.Title render={<h3 />}>{name}</Popover.Title>
            {why && <p role="alert">{why}</p>}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}
