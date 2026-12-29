import type { Editor } from "@tiptap/core";
import { useState } from "react";

import type { KindList } from "../../../client/shapes.ts";
import { Sign } from "../../../design/signs.tsx";
import { KINDS } from "../../questions.ts";
import { useAnswer } from "../../using.tsx";
import { Choices, type Spot } from "./menu.tsx";
import { add, endOf, listsOf, offersFor, type Beyond } from "./offers.ts";

/** "Add to this page", below the text. It offers the same as "/". */
export function Adding({ editor, beyond }: { editor: Editor; beyond: Beyond }) {
  const [spot, setSpot] = useState<Spot>();
  const [isList, setList] = useState(false);
  const { value: kinds } = useAnswer<KindList>(spot && isList ? KINDS : null);
  const lines = isList ? listsOf(kinds?.kinds) : offersFor(beyond);
  const close = () => {
    setSpot(undefined);
    setList(false);
  };
  return (
    <>
      <button type="button" className="add-here" aria-haspopup="menu" aria-expanded={spot !== undefined} onClick={(event) => setSpot(event.currentTarget.getBoundingClientRect())}>
        <Sign name="plus" />
        Add to this page
      </button>
      {spot && (
        <Choices
          name={isList ? "A list of" : "Add here"}
          says={[isList ? "A list of" : "Add here"]}
          lines={lines}
          spot={spot}
          onClose={close}
          onChoose={(id) => {
            const one = lines.find((line) => line.id === id);
            if (id === "list") return setList(true);
            close();
            const end = endOf(editor);
            if (one) add(editor, one, { from: end, to: end }, beyond);
            if (!["page", "property", "tab"].includes(id)) editor.view.focus();
          }}
        />
      )}
    </>
  );
}
