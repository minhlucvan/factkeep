import { Dialog as Base } from "@base-ui/react/dialog";
import type { ReactElement, ReactNode } from "react";

import { SignButton } from "./button.tsx";

/** Something that has to be answered before one goes on. Escape closes it, and `trigger` has the keyboard again. */
export function Dialog({ trigger, name, says, children, isOpen, onOpen }: { trigger: ReactElement; name: string; says?: string; children: ReactNode; isOpen: boolean; onOpen: (isOpen: boolean) => void }) {
  return (
    <Base.Root open={isOpen} onOpenChange={onOpen}>
      <Base.Trigger render={trigger} />
      <Base.Portal>
        <Base.Backdrop className="behind" />
        <Base.Popup className="dialog">
          <header>
            <Base.Title>{name}</Base.Title>
            <Base.Close render={<SignButton sign="close" name="Close" />} />
          </header>
          {says && <Base.Description className="soft">{says}</Base.Description>}
          {children}
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
