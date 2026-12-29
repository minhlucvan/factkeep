import { useRef, type KeyboardEvent, type ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";

export type Tab = { id: string; name: string; sign?: SignName; count?: number };

/** Which tab a key leads to, if it does. */
export function atKey(key: string, at: number, many: number): number | undefined {
  if (key === "ArrowRight") return (at + 1) % many;
  if (key === "ArrowLeft") return (at - 1 + many) % many;
  if (key === "Home") return 0;
  return key === "End" ? many - 1 : undefined;
}

/** The parts of one page, in one line. `children` stand at its end, such as a button for a new thing. */
export function Tabs<Id extends string>({ name, all, at, onChoose, children }: { name: string; all: readonly (Tab & { id: Id })[]; at: Id; onChoose: (id: Id) => void; children?: ReactNode }) {
  const list = useRef<HTMLDivElement>(null);
  const onKeyDown = (event: KeyboardEvent, now: number) => {
    const next = atKey(event.key, now, all.length);
    const one = next === undefined ? undefined : all[next];
    if (!one || event.metaKey || event.ctrlKey || event.altKey) return;
    event.preventDefault();
    list.current?.querySelectorAll<HTMLElement>("[role=tab]")[next!]?.focus();
    onChoose(one.id);
  };
  return (
    <div className="tabs">
      <div ref={list} role="tablist" aria-label={name}>
        {all.map(({ id, name, sign, count }, place) => (
          <button key={id} type="button" role="tab" aria-selected={id === at} tabIndex={id === at ? 0 : -1} onKeyDown={(event) => onKeyDown(event, place)} onClick={() => onChoose(id)}>
            {sign && <Sign name={sign} />}
            {name}
            {count !== undefined && <span className="soft">{count}</span>}
          </button>
        ))}
      </div>
      {children}
    </div>
  );
}
