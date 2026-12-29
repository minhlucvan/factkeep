import { Popover } from "@base-ui/react/popover";
import type { ReactElement, ReactNode } from "react";

/** A small window beside what opens it, with a few words and what one can do with them. The page behind it stays usable.
 * Escape closes it, and `trigger` has the keyboard again. */
export function Small({ trigger, name, children, isOpen, onOpen }: { trigger: ReactElement; name: string; children: ReactNode; isOpen?: boolean; onOpen?: (isOpen: boolean) => void }) {
  return (
    <Popover.Root {...(isOpen !== undefined && { open: isOpen })} onOpenChange={(next) => onOpen?.(next)}>
      <Popover.Trigger render={trigger} />
      <Popover.Portal>
        <Popover.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Popover.Popup className="menu note" aria-label={name}>
            {children}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}
