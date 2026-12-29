import { useId, type ReactNode } from "react";

import { Sign } from "./signs.tsx";

/** On or off, at once. Nothing has to be saved after it. */
export const Switch = ({ name, isOn, onTurn, disabled = false }: { name: string; isOn: boolean; onTurn: (isOn: boolean) => void; disabled?: boolean }) => (
  <button type="button" className="switch" role="switch" aria-checked={isOn} aria-label={name} disabled={disabled} onClick={() => onTurn(!isOn)} />
);

/** One of a few, all of them in sight. More than four, or long names, need a menu. */
export function Choice<Id extends string>({ name, all, at, onChoose }: { name: string; all: readonly { id: Id; name: string }[]; at: Id; onChoose: (id: Id) => void }) {
  const group = useId();
  return (
    <div className="choice" role="radiogroup" aria-label={name}>
      {all.map(({ id, name }) => (
        <label key={id}>
          <input type="radio" name={group} value={id} checked={id === at} onChange={() => onChoose(id)} />
          {name}
        </label>
      ))}
    </div>
  );
}

/** One thing that can be set, or done: what it is, a few words about it, and at the end what changes it. */
export const Setting = ({ name, says, children }: { name: ReactNode; says?: ReactNode; children?: ReactNode }) => (
  <div className="set">
    <div>
      <b>{name}</b>
      {says && <small>{says}</small>}
    </div>
    {children}
  </div>
);

/** Who it is, in one round sign. The name stands beside it. */
export const Avatar = ({ name, isAgent = false }: { name: string; isAgent?: boolean }) => (
  <span className={isAgent ? "avatar agent" : "avatar"} aria-hidden="true">
    {isAgent ? <Sign name="agent" /> : ([...name][0] ?? "?").toLocaleUpperCase("en-GB")}
  </span>
);
