import type { ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";

export type Property = { id: string; name: string; sign: SignName; value: ReactNode };

/** The properties of a page. With none of them there is no line either. */
export function Properties({ all, children }: { all: readonly Property[]; children?: ReactNode }) {
  if (all.length === 0 && !children) return null;
  return (
    <div className="properties">
      <dl>
        {all.map(({ id, name, sign, value }) => (
          <div key={id}>
            <dt>
              <Sign name={sign} />
              {name}
            </dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      {children}
    </div>
  );
}
