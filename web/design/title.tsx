import { useEffect, useRef, useState } from "react";

/** What a page is called that nobody gave a title. In the box for the title that is an empty one, and a page has to have one. */
export const UNTITLED = "Untitled";

/** The title, to read and to write. A reader hears a heading, as on every other page. `onEnter` goes on to the text. */
export function Title({ title, writes, onTitle, onEnter }: { title: string; writes: boolean; onTitle: (title: string) => void; onEnter: () => void }) {
  const box = useRef<HTMLTextAreaElement>(null);
  /** What stands in the box while someone writes. It can be empty or end with a space, and a title cannot. */
  const [typed, setTyped] = useState<string>();
  const words = typed ?? (title === UNTITLED ? "" : title);
  useEffect(() => {
    // Most browsers know how high a box with these words is.
    const own = box.current;
    if (!own || CSS.supports("field-sizing", "content")) return;
    own.style.height = "auto";
    own.style.height = `${own.scrollHeight}px`;
  }, [words]);
  return (
    <>
      <h1 className="unseen">{title}</h1>
      <textarea
        ref={box}
        id="title"
        rows={1}
        placeholder={UNTITLED}
        aria-label="Title"
        readOnly={!writes}
        value={words}
        onChange={(event) => {
          const now = event.target.value.replace(/\n/g, " ");
          setTyped(now);
          onTitle(now);
        }}
        onBlur={() => setTyped(undefined)}
        onKeyDown={(event) => {
          if (event.key !== "Enter" || event.metaKey || event.ctrlKey || event.nativeEvent.isComposing) return;
          event.preventDefault();
          onEnter();
        }}
      />
    </>
  );
}
