import type { Editor } from "@tiptap/core";
import { useState } from "react";

import type { KindList } from "../../../client/shapes.ts";
import type { ViewList } from "../../../client/views.ts";
import { Sign } from "../../../design/signs.tsx";
import { KINDS, VIEWS } from "../../questions.ts";
import { useAnswer } from "../../using.tsx";
import { Choices, type Spot } from "./menu.tsx";
import { add, endOf, listsOf, offersFor, viewsOf, type Beyond } from "./offers.ts";

/** "Add to this page", below the text. It offers the same as "/". */
export function Adding({ editor, beyond }: { editor: Editor; beyond: Beyond }) {
  const [spot, setSpot] = useState<Spot>();
  /** Of what somebody asked for one and has yet to say which. */
  const [step, setStep] = useState<"list" | "view">();
  const { value: kinds } = useAnswer<KindList>(spot && step === "list" ? KINDS : null);
  const { value: all } = useAnswer<ViewList>(spot ? VIEWS : null);
  const views = viewsOf(all?.views);
  const lines = step === "list" ? listsOf(kinds?.kinds) : step === "view" ? views : offersFor(beyond, views.length > 0);
  const name = step === "list" ? "A list of" : step === "view" ? "Views" : "Add here";
  const close = () => {
    setSpot(undefined);
    setStep(undefined);
  };
  return (
    <>
      <button type="button" className="add-here" aria-haspopup="menu" aria-expanded={spot !== undefined} onClick={(event) => setSpot(event.currentTarget.getBoundingClientRect())}>
        <Sign name="plus" />
        Add to this page
      </button>
      {spot && (
        <Choices
          name={name}
          says={[name]}
          lines={lines}
          spot={spot}
          onClose={close}
          onChoose={(id) => {
            const one = lines.find((line) => line.id === id);
            if (id === "list" || id === "view") return setStep(id);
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
