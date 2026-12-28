import type { Editor } from "@tiptap/core";
import { toggleMark } from "@tiptap/pm/commands";
import { TextSelection } from "@tiptap/pm/state";
import { useLayoutEffect, useRef, useState } from "react";

import { addressFrom, BLOCKS, kindOf, link, linkOf, turnInto, type Kind } from "./acts.ts";
import { Address, Choices, type Spot } from "./menu.tsx";

const LOOKS = [
  { mark: "bold", name: "Bold", sign: <b>B</b> },
  { mark: "italic", name: "Italic", sign: <i>i</i> },
  { mark: "strike", name: "Strike", sign: "S" },
  { mark: "code", name: "Code", sign: "‹›" },
];
/** Below this, the bar would lie over the bar of the page. */
const [HIGHEST, GAP, EDGE] = [50, 8, 8];

export const turns = BLOCKS.filter(({ id }) => id !== "line" && id !== "table").map(({ id, name, sign }) => ({ id, name, sign }));

/** The bar over chosen words: what they are, how they look, and where they lead. */
export function Bubble({ editor, onAsk }: { editor: Editor; onAsk?: ((words: string) => void) | undefined }) {
  const bar = useRef<HTMLDivElement>(null);
  const [opens, setOpens] = useState<{ what: "turn" | "link"; spot: Spot }>();
  const { state, view } = editor;
  const { selection } = state;
  const { from, to } = selection;
  const isChosen = editor.isEditable && !selection.empty && selection instanceof TextSelection && kindOf(state) !== "code";
  const isThere = isChosen && (editor.isFocused || bar.current?.contains(document.activeElement) === true);
  useLayoutEffect(() => {
    const own = bar.current;
    if (!own || !isThere) return;
    const { left, top } = view.coordsAtPos(from);
    const { width, height } = own.getBoundingClientRect();
    own.style.left = `${Math.max(EDGE, Math.min(left, innerWidth - width - EDGE))}px`;
    own.style.top = `${top - height - GAP < HIGHEST ? view.coordsAtPos(to).bottom + GAP : top - height - GAP}px`;
  });
  const href = isChosen ? linkOf(state) : undefined;
  const run = (act: ReturnType<typeof turnInto>) => {
    act(editor.state, view.dispatch);
    view.focus();
  };
  const close = () => {
    setOpens(undefined);
    view.focus();
  };
  const open = (what: "turn" | "link", button: HTMLButtonElement) => setOpens({ what, spot: button.getBoundingClientRect() });
  return (
    <>
      <div ref={bar} id="bubble" role="toolbar" aria-label="How the chosen words look" hidden={!isThere} onPointerDown={(event) => event.preventDefault()}>
        <button type="button" aria-haspopup="menu" aria-expanded={opens?.what === "turn"} onClick={(event) => open("turn", event.currentTarget)}>
          Turn into
        </button>
        {LOOKS.map(({ mark, name, sign }) => (
          <button key={mark} type="button" aria-label={name} aria-pressed={isChosen && editor.isActive(mark)} onClick={() => run(toggleMark(state.schema.marks[mark]!))}>
            {sign}
          </button>
        ))}
        <button type="button" aria-pressed={href !== undefined} onClick={(event) => open("link", event.currentTarget)}>
          Link
        </button>
        {onAsk && (
          <button type="button" onClick={() => onAsk(state.doc.textBetween(from, to, " "))}>
            Ask
          </button>
        )}
      </div>
      {opens?.what === "turn" && (
        <Choices
          name="Turn into"
          lines={turns}
          spot={opens.spot}
          onClose={close}
          onChoose={(id) => {
            setOpens(undefined);
            // What it is already stays. The menu says what a person wants, and is no switch.
            run((now, dispatch) => kindOf(now) === id || turnInto(id as Kind)(now, dispatch));
          }}
        />
      )}
      {opens?.what === "link" && (
        <Choices
          name="Link"
          lines={href === undefined ? [] : [{ id: "remove", name: "Remove the link", sign: "close" }]}
          spot={opens.spot}
          field={
            <Address
              start={href ?? ""}
              onSave={(words) => {
                const address = addressFrom(words);
                if (!address) return false;
                setOpens(undefined);
                run(link(address));
                return true;
              }}
            />
          }
          onClose={close}
          onChoose={() => {
            setOpens(undefined);
            run(link(null));
          }}
        />
      )}
    </>
  );
}
