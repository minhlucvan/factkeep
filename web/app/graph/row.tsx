import { Dot } from "../../design/drawing.tsx";
import { dotOf } from "./choosing.ts";
import type { Thing } from "./things.ts";

/** One thing in a list. A press chooses it. */
export const ThingRow = ({ one, says = "", onChoose }: { one: Thing; says?: string; onChoose: (one: Thing) => void }) => (
  // A browser that gives no focus to a pressed button would close the list before the press counts.
  <button type="button" className="graph-row" onMouseDown={(event) => event.preventDefault()} onClick={() => onChoose(one)}>
    <Dot color={dotOf(one)} mark={one.mark} />
    <span>
      <bdi>{one.title}</bdi>
    </span>
    <small>{says}</small>
  </button>
);
