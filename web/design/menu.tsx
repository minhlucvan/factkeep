import { Menu as Base } from "@base-ui/react/menu";
import { Fragment, type MouseEvent, type ReactElement } from "react";

import { Sign, type SignName } from "./signs.tsx";

/** With `href` it is a link, which a person can open in another tab too. */
export type MenuItem = { href?: string; id: string; name: string; sign?: SignName; says?: string; isChosen?: boolean; isOff?: boolean };
/** Things that belong together, with a name above them if they need one. */
export type MenuGroup = { name?: string; items: readonly MenuItem[] };

/** What one can do here. `trigger` is the button that opens it, and it has the keyboard again when it closes. */
export function Menu({ trigger, groups, onChoose, onOpen }: { trigger: ReactElement; groups: readonly MenuGroup[]; onChoose: (id: string, event: MouseEvent) => void; onOpen?: (isOpen: boolean) => void }) {
  return (
    <Base.Root onOpenChange={(isOpen) => onOpen?.(isOpen)}>
      <Base.Trigger render={trigger} />
      <Base.Portal>
        <Base.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Base.Popup className="menu">
            {groups.map((group, at) => (
              <Fragment key={group.name ?? at}>
                {at > 0 && !group.name && <Base.Separator className="between" />}
                <Base.Group>
                  {group.name && <Base.GroupLabel className="group">{group.name}</Base.GroupLabel>}
                  {group.items.map((item) =>
                    item.href === undefined ? (
                      <Base.Item key={item.id} className="item" disabled={item.isOff} label={item.name} onClick={(event) => onChoose(item.id, event)}>
                        <Inside item={item} />
                      </Base.Item>
                    ) : (
                      <Base.LinkItem key={item.id} className="item" href={item.href} label={item.name} closeOnClick onClick={(event) => onChoose(item.id, event)}>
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
