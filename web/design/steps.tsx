import { useId, type ReactNode } from "react";

import { Sign } from "./signs.tsx";

export type Step = { id: string; name: string; state: "done" | "now" | "later"; says: ReactNode; children?: ReactNode };

/** A card with steps, one after the other. One sees which are done and which is next, and a screen reader says it. */
export function Steps({ name, all, children }: { name: string; all: readonly Step[]; children?: ReactNode }) {
  const id = useId();
  return (
    <section className="steps" aria-labelledby={id}>
      <h2 id={id}>{name}</h2>
      <ol>
        {all.map((step, at) => (
          <li key={step.id} className={step.state} aria-current={step.state === "now" ? "step" : undefined}>
            <span className="mark" aria-hidden="true">
              {step.state === "done" ? <Sign name="tick" /> : at + 1}
            </span>
            <div>
              <h3>
                {step.name}
                {step.state === "done" && <span className="unseen">, done</span>}
              </h3>
              <p className="soft">{step.says}</p>
              {step.children}
            </div>
          </li>
        ))}
      </ol>
      {children}
    </section>
  );
}
