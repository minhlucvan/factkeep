import { useId } from "react";

import { Dot, LineSample, type DotColor } from "../../design/drawing.tsx";
import { isOfKind, type Filters } from "./choosing.ts";
import { groupOf, STATE_DOT, type GraphPlace, type LineKind, type State, type Thing } from "../drawing/index.ts";
import { BESIDE, LINES, stateWords } from "./words.ts";

type Own = { things: readonly Thing[]; places: readonly GraphPlace[]; filters: Filters; decides: boolean; isOpen: boolean; onOpen: (isOpen: boolean) => void; onChange: (filters: Filters) => void };
const STATES: State[] = ["approved", "nobody", "waits", "apart", "refused", "old", "none"];

/** Which lines and things are shown, and what the colours say. */
export function ShowBox({ things, places, filters, decides, isOpen, onOpen, onChange }: Own) {
  const color = useId();
  const { lines, kinds, by, off } = filters;
  const all = things.filter((one) => isOfKind(one, filters));
  const groups: { id: string; name: string; dot: DotColor }[] = by === "place" ? [...places.map(({ key, name, dot }) => ({ id: key, name, dot })), { id: "other", name: "Other", dot: "other" }] : STATES.map((one) => ({ id: one, name: stateWords(one, decides), dot: STATE_DOT[one] }));
  const turn = (id: string) => {
    const next = new Set(off);
    if (!next.delete(id)) next.add(id);
    onChange({ ...filters, off: next });
  };
  return (
    <details className="graph-box graph-show" open={isOpen} onToggle={({ currentTarget }) => onOpen(currentTarget.open)}>
      <summary>Show</summary>
      <h2>Lines</h2>
      {(Object.keys(LINES) as LineKind[]).map((one) => (
        <label key={one}>
          <input type="checkbox" checked={lines[one]} onChange={({ target }) => onChange({ ...filters, lines: { ...lines, [one]: target.checked } })} />
          {LINES[one]}
          <LineSample kind={one} />
        </label>
      ))}
      <h2>Also show</h2>
      {(Object.keys(BESIDE) as (keyof Filters["kinds"])[]).map((one) => (
        <label key={one}>
          <input type="checkbox" checked={kinds[one]} onChange={({ target }) => onChange({ ...filters, kinds: { ...kinds, [one]: target.checked } })} />
          {BESIDE[one]}
        </label>
      ))}
      <h2>
        <label htmlFor={color}>Colour by</label>
      </h2>
      <select id={color} value={by} onChange={({ target }) => onChange({ ...filters, by: target.value === "standing" ? "standing" : "place", off: new Set() })}>
        <option value="place">Place</option>
        <option value="standing">Approved or not</option>
      </select>
      <div className="graph-key">
        {groups.map(({ id, name, dot }) => {
          const count = all.filter((one) => groupOf(one, by) === id).length;
          return (
            count > 0 && (
              <button key={id} type="button" className={off.has(id) ? "off" : undefined} aria-pressed={!off.has(id)} onClick={() => turn(id)}>
                <Dot color={dot} />
                <bdi>{name}</bdi>
                <small>{count}</small>
              </button>
            )
          );
        })}
        {by === "place" && <span className="soft">A green ring: approved</span>}
      </div>
    </details>
  );
}
