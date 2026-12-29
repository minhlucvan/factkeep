import { Popover } from "@base-ui/react/popover";
import { useRef, type ReactElement, type ReactNode } from "react";

/** A small window beside what opens it, with a few words and what one can do with them. The page behind it stays usable.
 * Escape closes it, and `trigger` has the keyboard again. Words in a text are no trigger: `at` says where they stand now,
 * and `takes` whether the first box in the window gets the keyboard. */
export function Small({ trigger, at, takes, name, children, isOpen, onOpen }: { trigger?: ReactElement; at?: () => DOMRect; takes?: boolean; name: string; children: ReactNode; isOpen?: boolean; onOpen?: (isOpen: boolean) => void }) {
  const popup = useRef<HTMLDivElement>(null);
  return (
    <Popover.Root {...(isOpen !== undefined && { open: isOpen })} onOpenChange={(next) => onOpen?.(next)}>
      {trigger && <Popover.Trigger render={trigger} />}
      <Popover.Portal>
        <Popover.Positioner sideOffset={4} {...(at && { anchor: { getBoundingClientRect: at } })} align="start" collisionPadding={8} className="above">
          <Popover.Popup ref={popup} className="menu note" aria-label={name} {...(takes !== undefined && { initialFocus: () => (takes ? (popup.current?.querySelector("input") ?? true) : false) })}>
            {children}
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}
