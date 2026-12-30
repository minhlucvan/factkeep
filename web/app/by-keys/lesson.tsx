import { useEffect, useRef, useState } from "react";

import { Button } from "../../design/button.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page } from "../frame/index.tsx";
import { hears, useCommands } from "../keys.ts";
import { LOOKS } from "../looks.ts";
import { useGoing, useTelling } from "../using.tsx";
import { Caps } from "./caps.tsx";
import { after, COURSE } from "./course.ts";
import "./lesson.css";

/** They exist only here, and lead nowhere. */
const EXAMPLES = [
  { id: "a", name: "Price of oat milk", says: "2.10 would become 2.25, from the list of the supplier" },
  { id: "b", name: "Opening hours", says: "Saturday would end at 17:00 instead of 18:00" },
  { id: "c", name: "Welcome letter", says: "One sentence shorter, and the new address" },
];

/** A few keys, tried on examples. It decides nothing real and sends nothing. */
export function Lesson() {
  const { say } = useTelling();
  const { go } = useGoing();
  const [at, setAt] = useState(0);
  const [gone, setGone] = useState<readonly string[]>([]);
  const list = useRef<HTMLUListElement>(null);
  useEffect(() => hears((what) => void (what.is === "done" && setAt((at) => after(at, what.id)))), []);
  const left = EXAMPLES.filter(({ id }) => !gone.includes(id));
  const back = () => setGone((all) => all.slice(0, -1));
  useCommands({
    yes: () => {
      const rows = [...(list.current?.children ?? [])];
      const one = left[rows.findIndex((row) => row.contains(document.activeElement))];
      if (!one) return say({ says: "Choose a line first", stays: 2_600 });
      setGone((all) => [...all, one.id]);
      say({ says: `Yes to “${one.name}”, an example`, undo: back, isOwnUndo: true });
    },
    ...(gone.length > 0 && {
      undo: () => {
        back();
        say({ says: "Taken back", stays: 1_600 });
      },
    }),
  });
  const step = COURSE[at];
  return (
    <Page look={LOOKS.today} title="Learn the keys">
      <div className="lesson" role="status">
        {step ? (
          <>
            <Caps of={step.id} />
            <p>{step.says}</p>
            <span className="soft">
              {at + 1} of {COURSE.length}
            </span>
          </>
        ) : (
          <p>That was all.</p>
        )}
        <Button kind="quiet" onClick={() => go("/today")}>
          Stop
        </Button>
      </div>
      <h2>Examples</h2>
      <ul className="lst" data-list="" ref={list}>
        {left.map(({ id, name, says }) => (
          <li key={id}>
            <Tile look={LOOKS.tips} />
            <div className="t">
              <b>
                <a href={`#${id}`} onClick={(event) => event.preventDefault()}>
                  {name}
                </a>
              </b>
              <p className="soft">{says}</p>
            </div>
          </li>
        ))}
      </ul>
    </Page>
  );
}
