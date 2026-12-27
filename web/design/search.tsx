import { Combobox } from "@base-ui/react/combobox";
import { useId, useState } from "react";

import { Tile, type Look } from "./tile.tsx";

export type Found = { id: string; name: string; look?: Look };

/** A box that finds one of many while a person types. `counted` says how many there are, such as "3 people". */
export function Search({ name, hint, all, chosen, onChoose, counted }: { name: string; hint: string; all: readonly Found[]; chosen: string | undefined; onChoose: (id: string | undefined) => void; counted: (many: number) => string }) {
  const id = useId();
  const { contains } = Combobox.useFilter();
  const now = all.find((one) => one.id === chosen) ?? null;
  const [typed, setTyped] = useState(now?.name ?? "");
  // What stands there after a choice is no question, so all of them are offered again.
  const found = typed === now?.name ? all : all.filter((one) => contains(one.name, typed));
  return (
    <Combobox.Root
      items={all}
      filteredItems={found}
      value={now}
      itemToStringLabel={(one: Found) => one.name}
      onValueChange={(one) => onChoose(one?.id)}
      inputValue={typed}
      onInputValueChange={setTyped}
      autoHighlight
    >
      <div className="box">
        <label htmlFor={id}>{name}</label>
        <Combobox.Input id={id} placeholder={hint} />
      </div>
      <Combobox.Portal>
        <Combobox.Positioner sideOffset={4} align="start" collisionPadding={8} className="above">
          <Combobox.Popup className="menu">
            <Combobox.Status className="group">{counted(found.length)}</Combobox.Status>
            <Combobox.List>
              {(one: Found) => (
                <Combobox.Item key={one.id} value={one} className="item">
                  {one.look && <Tile look={one.look} />}
                  <span>{one.name}</span>
                </Combobox.Item>
              )}
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  );
}
