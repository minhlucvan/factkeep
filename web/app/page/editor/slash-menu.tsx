import type { Editor } from "@tiptap/core";
import { useEffect, useId, useState } from "react";

import { insert } from "./acts.ts";
import type { First } from "./keys.ts";
import { placeOfSlash } from "./looks.ts";
import { goal, Offers, optionId } from "./menu.tsx";
import { found, slash } from "./slash.ts";

/** What stands behind a `/`, as a list to choose from while one goes on writing. */
export function SlashMenu({ editor, first }: { editor: Editor; first: First }) {
  const id = useId();
  const [at, setAt] = useState(0);
  /** Where a person said with Escape that a sign is only a sign. */
  const [closed, setClosed] = useState<number>();
  const asked = editor.isEditable && editor.isFocused ? slash(editor.state) : undefined;
  const lines = asked && asked.from !== closed ? found(asked.query) : [];
  const chosen = lines[Math.min(at, lines.length - 1)];
  useEffect(() => setAt(0), [asked?.query]);
  useEffect(() => {
    if (!asked) setClosed(undefined);
  }, [!asked]);
  const choose = (block: string) => {
    const one = lines.find((line) => line.id === block);
    if (one && asked) insert(one.id, asked)(editor.state, editor.view.dispatch);
    editor.view.focus();
  };
  useEffect(() => {
    const text = editor.view.dom;
    if (!chosen || !asked) {
      text.removeAttribute("aria-activedescendant");
      text.removeAttribute("aria-controls");
      return;
    }
    text.setAttribute("aria-controls", "sug");
    text.setAttribute("aria-activedescendant", optionId(id, chosen.id));
    first.current = (event) => {
      const next = ["ArrowDown", "ArrowUp"].includes(event.key) ? goal(event.key, lines.indexOf(chosen), lines.length) : undefined;
      if (next !== undefined) setAt(next);
      else if (event.key === "Enter" || event.key === "Tab") choose(chosen.id);
      else if (event.key === "Escape") setClosed(asked.from);
      else return false;
      return true;
    };
    return () => {
      first.current = undefined;
    };
  });
  return (
    <>
      <p className="unseen" role="status">
        {chosen ? `${lines.length === 1 ? "1 block" : `${lines.length} blocks`}. Arrow keys choose, and Enter takes one.` : ""}
      </p>
      {chosen && asked && <Offers id={id} lines={lines} at={lines.indexOf(chosen)} spot={placeOfSlash(editor.view, asked.from)} onChoose={choose} />}
    </>
  );
}
