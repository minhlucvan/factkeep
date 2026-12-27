import type { ReactNode } from "react";

/** The yellow line above a page that a person has to look at again. `more` opens inside the same yellow. */
export function Note({ children, action, more }: { children: ReactNode; action?: ReactNode; more?: ReactNode }) {
  return (
    <div className="yellow" role="note">
      <p>{children}</p>
      {action}
      {more && <div className="more">{more}</div>}
    </div>
  );
}
