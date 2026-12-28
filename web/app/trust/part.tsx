import { useId, type ReactNode } from "react";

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
