import { useRef, useState } from "react";

import { StartWork } from "../starting.tsx";

/** "Start", for whoever may write. */
export function Start({ page, title, isNamed = false }: { page: string; title: string; isNamed?: boolean }) {
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <button ref={button} type="button" className="main" aria-label={isNamed ? `Start ${title}` : undefined} aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Start
      </button>
      <StartWork page={page} title={title} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} />
    </>
  );
}
