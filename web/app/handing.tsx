import { useLayoutEffect, useRef, type ReactNode } from "react";

import { toPage } from "./heights.ts";

/** Something that goes away by itself. If it had the keyboard, the page gets that, so that it is never lost. */
export function Handing({ className, children }: { className?: string; children: ReactNode }) {
  const own = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const part = own.current;
    return () => {
      if (part?.contains(document.activeElement)) toPage();
    };
  }, []);
  return (
    <div ref={own} className={className}>
      {children}
    </div>
  );
}
