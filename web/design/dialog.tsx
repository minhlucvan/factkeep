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
  /** Stands beside the name, such as the place that it is about. */
  beside?: ReactNode;
  isWide?: boolean;
};

/** Something that has to be answered before one goes on. Escape closes it, and `trigger` has the keyboard again.
 * What is to be written has it first. Whoever went on to another page meanwhile keeps the keyboard there. */
export function Dialog({ trigger, back, name, says, children, isOpen, onOpen, isHeld = false, beside, isWide = false }: Own) {
  const popup = useRef<HTMLDivElement>(null);
  // The popup is known here after it is gone too.
  const keep = (it: HTMLDivElement | null) => {
    if (it) popup.current = it;
  };
  const goesBack = () => {
    const now = document.activeElement;
    return !now || now === document.body || popup.current?.contains(now) ? (back?.current ?? true) : false;
  };
  return (
    <Base.Root open={isOpen} onOpenChange={(next) => (next || !isHeld) && onOpen(next)}>
      {trigger && <Base.Trigger render={trigger} />}
      <Base.Portal>
        <Base.Backdrop className="behind" />
        <Base.Popup ref={keep} className={isWide ? "dialog wide" : "dialog"} initialFocus={() => popup.current?.querySelector<HTMLElement>("input, textarea") ?? true} finalFocus={goesBack}>
          <header>
            <Base.Title>{name}</Base.Title>
            {beside}
            {!isHeld && <Base.Close render={<SignButton sign="close" name="Close" />} />}
          </header>
          {says && <Base.Description className="soft">{says}</Base.Description>}
          {children}
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
