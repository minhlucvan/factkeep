import type { ComponentProps, ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";

type Own = Omit<ComponentProps<"button">, "className" | "style" | "type">;

/** `main` is the one thing that matters most here, and there is at most one of them in sight. */
export function Button({ kind = "line", isSubmit = false, ...own }: Own & { kind?: "main" | "line" | "quiet"; isSubmit?: boolean; children: ReactNode }) {
  return <button type={isSubmit ? "submit" : "button"} {...own} className={`button ${kind}`} />;
}

/** A sign alone. Its name is what a screen reader says and what stands there when the mouse rests on it. `isInRow` is one
 * at the end of a row at the side, which is there for the mouse and the keyboard only when they are at the row. */
export function SignButton({ sign, name, isInRow = false, ...own }: Omit<Own, "name" | "children"> & { sign: SignName; name: string; isInRow?: boolean }) {
  return (
    <button type="button" {...own} aria-label={name} title={name} className={isInRow ? "ad" : "ib"}>
      <Sign name={sign} />
    </button>
  );
}
