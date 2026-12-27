import type { ReactNode } from "react";

type Own = { children: ReactNode; /** What a screen reader says before it. */ says?: string | undefined };

/** A line below it and a line through it are seen without color too. */
export const New = ({ children, says }: Own) => (
  <ins>
    {says && <span className="unseen">{`${says}: `}</span>}
    {children}
  </ins>
);
export const Gone = ({ children, says }: Own) => (
  <del>
    {says && <span className="unseen">{`${says}: `}</span>}
    {children}
  </del>
);
