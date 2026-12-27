import { Menu as Base } from "@base-ui/react/menu";
import { Fragment, type ReactElement } from "react";

import { Sign, type SignName } from "./signs.tsx";

export type MenuItem = { id: string; name: string; sign?: SignName; says?: string; isChosen?: boolean; isOff?: boolean };
/** Things that belong together, with a name above them if they need one. */
export type MenuGroup = { name?: string; items: readonly MenuItem[] };

/** What one can do here. `trigger` is the button that opens it, and it has the keyboard again when it closes. */
export function Menu({ trigger, groups, onChoose }: { trigger: ReactElement; groups: readonly MenuGroup[]; onChoose: (id: string) => void }) {
  return (
    <Base.Root>
      <Base.Trigger render={trigger} />
      <Base.Portal>
        <Base.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Base.Popup className="menu">
            {groups.map((group, at) => (
              <Fragment key={group.name ?? at}>
                {at > 0 && !group.name && <Base.Separator className="between" />}
                <Base.Group>
                  {group.name && <Base.GroupLabel className="group">{group.name}</Base.GroupLabel>}
                  {group.items.map(({ id, name, sign, says, isChosen, isOff }) => (
                    <Base.Item key={id} className="item" disabled={isOff} label={name} onClick={() => onChoose(id)}>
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
                    </Base.Item>
                  ))}
                </Base.Group>
              </Fragment>
            ))}
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  );
}
