import { useId, type ReactNode } from "react";

import { useGoing } from "../using.tsx";

/** One part of a page about policies and mandates. */
export function Part({ name, children }: { name: string; children: ReactNode }) {
  const title = useId();
  return (
    <section aria-labelledby={title}>
      {/* It is the second level of the page, and the third in the design. */}
      <h3 id={title} aria-level={2}>
        {name}
      </h3>
      {children}
    </section>
  );
}

/** A way to another page. A quiet one stands in a sentence or beside a property. */
export function Way({ to, isQuiet = false, children }: { to: string; isQuiet?: boolean; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} className={isQuiet ? "men" : undefined} onClick={onOpen}>
      {children}
    </a>
  );
}
