import { Combobox } from "@base-ui/react/combobox";
import type { ReactElement } from "react";

import { Sign, type SignName } from "./signs.tsx";

/** `says` stands small below the name, and finds it too. */
export type Found = { id: string; name: string; sign: SignName; says?: string };

/** A menu with a box on top, to choose one of many. `trigger` is the button that opens it, and it has the keyboard again
 * when it closes. `name` is what a person chooses. `counted` says how many there are, such as "3 people". Only a screen
 * reader says that: everyone else sees the list get shorter. */
export function Search({ trigger, name, hint, all, chosen, onChoose, counted }: { trigger: ReactElement; name: string; hint: string; all: readonly Found[]; chosen: string | undefined; onChoose: (id: string) => void; counted: (many: number) => string }) {
  return (
    <Combobox.Root
      items={all}
      value={all.find((one) => one.id === chosen) ?? null}
      itemToStringLabel={(one: Found) => (one.says ? `${one.name} ${one.says}` : one.name)}
      onValueChange={(one) => one && onChoose(one.id)}
      autoHighlight
    >
      <Combobox.Trigger render={trigger} aria-label={name} />
      <Combobox.Portal>
        <Combobox.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Combobox.Popup className="menu" aria-label={name}>
            <Combobox.Input placeholder={hint} aria-label={name} />
            <Combobox.Status className="unseen">
              <Count counted={counted} />
            </Combobox.Status>
            <Combobox.List>
              {(one: Found) => (
                <Combobox.Item key={one.id} value={one} className="item">
                  <Sign name={one.sign} />
                  <span>
                    {one.name}
                    {one.says && <small>{one.says}</small>}
                  </span>
                </Combobox.Item>
              )}
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  );
}

function Count({ counted }: { counted: (many: number) => string }) {
  return counted(Combobox.useFilteredItems().length);
}
