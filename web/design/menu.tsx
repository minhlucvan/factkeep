import { Menu as Base } from "@base-ui/react/menu";
import { Fragment, useEffect, useRef, type MouseEvent, type ReactElement } from "react";

import { Sign, type SignName } from "./signs.tsx";

/** With `href` it is a link, which a person can open in another tab too. With `isStay` the menu stays open, and with
 * `isLeading` something else takes the keyboard when it closes. */
export type MenuItem = { href?: string; id: string; name: string; sign?: SignName; says?: string; isChosen?: boolean; isOff?: boolean; isStay?: boolean; isLeading?: boolean };
/** Things that belong together, with a name above them if they need one. */
export type MenuGroup = { name?: string; items: readonly MenuItem[] };

/** What one can do here. `trigger` is the button that opens it, and it has the keyboard again when it closes. A new `step`
 * says that other things stand in it now, and the keyboard goes to the first of them. */
export function Menu({ trigger, groups, step = "", onChoose, onOpen }: { trigger: ReactElement; groups: readonly MenuGroup[]; step?: string; onChoose: (id: string, event: MouseEvent) => void; onOpen?: (isOpen: boolean) => void }) {
  const popup = useRef<HTMLDivElement>(null);
  const before = useRef(step);
  const isLed = useRef(false);
  // The popup is known here after it is gone too.
  const keep = (it: HTMLDivElement | null) => {
    if (it) popup.current = it;
  };
  /** While it fades, a person may have gone on already, and then the keyboard stays with them. */
  const goesBack = () => {
    const at = document.activeElement;
    return !isLed.current && (!at || at === document.body || !!popup.current?.contains(at));
  };
  const choose = (item: MenuItem, event: MouseEvent) => {
    isLed.current = item.isLeading ?? false;
    onChoose(item.id, event);
  };
  useEffect(() => {
    if (before.current !== step) popup.current?.querySelector<HTMLElement>("[role=menuitem]")?.focus();
    before.current = step;
  }, [step]);
  return (
    <Base.Root onOpenChange={(isOpen) => {
        if (isOpen) isLed.current = false;
        onOpen?.(isOpen);
      }}>
      <Base.Trigger render={trigger} />
      <Base.Portal>
        <Base.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Base.Popup ref={keep} className="menu" finalFocus={goesBack}>
            {groups.map((group, at) => (
              <Fragment key={group.name ?? at}>
                {at > 0 && !group.name && <Base.Separator className="between" />}
                <Base.Group>
                  {group.name && <Base.GroupLabel className="group">{group.name}</Base.GroupLabel>}
                  {group.items.map((item) =>
                    item.href === undefined ? (
                      <Base.Item key={item.id} className="item" disabled={item.isOff} closeOnClick={!item.isStay} label={item.name} onClick={(event) => choose(item, event)}>
                        <Inside item={item} />
                      </Base.Item>
                    ) : (
                      <Base.LinkItem key={item.id} className="item" href={item.href} label={item.name} closeOnClick onClick={(event) => choose(item, event)}>
                        <Inside item={item} />
                      </Base.LinkItem>
                    ),
                  )}
                </Base.Group>
              </Fragment>
            ))}
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  );
}

function Inside({ item: { name, sign, says, isChosen } }: { item: MenuItem }) {
  return (
    <>
      {sign && <Sign name={sign} />}
      <span>
        {name}
        {says && <small>{says}</small>}
      </span>
      {isChosen && (
        <>
          <span className="unseen">, chosen</span>
          <Sign name="check" />
        </>
      )}
    </>
  );
}
