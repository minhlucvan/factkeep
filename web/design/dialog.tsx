import { Dialog as Base } from "@base-ui/react/dialog";
import { useRef, type ReactElement, type ReactNode, type RefObject } from "react";

import { SignButton } from "./button.tsx";

type Own = {
  /** The button that opens it. Without one, `back` has the keyboard afterwards. */
  trigger?: ReactElement;
  back?: RefObject<HTMLElement | null>;
  name: string;
  says?: string;
  children: ReactNode;
  isOpen: boolean;
  onOpen: (isOpen: boolean) => void;
  /** It shows something that nobody can see again. So it only closes with a button inside. */
  isHeld?: boolean;
};

/** Something that has to be answered before one goes on. Escape closes it, and `trigger` has the keyboard again.
 * What is to be written has it first. */
export function Dialog({ trigger, back, name, says, children, isOpen, onOpen, isHeld = false }: Own) {
  const popup = useRef<HTMLDivElement>(null);
  return (
    <Base.Root open={isOpen} onOpenChange={(next) => (next || !isHeld) && onOpen(next)}>
      {trigger && <Base.Trigger render={trigger} />}
      <Base.Portal>
        <Base.Backdrop className="behind" />
        <Base.Popup ref={popup} className="dialog" initialFocus={() => popup.current?.querySelector<HTMLElement>("textarea, input") ?? true} finalFocus={back}>
          <header>
            <Base.Title>{name}</Base.Title>
            {!isHeld && <Base.Close render={<SignButton sign="close" name="Close" />} />}
          </header>
          {says && <Base.Description className="soft">{says}</Base.Description>}
          {children}
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
