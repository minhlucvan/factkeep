import { CSPProvider } from "@base-ui/react/csp-provider";
import { Combobox } from "@base-ui/react/combobox";
import { Menu } from "@base-ui/react/menu";
import { useState } from "react";
import { createRoot } from "react-dom/client";

import "./trial.css";

const FIRST = ["Ana", "Bao", "Chloé", "Đức", "Emre", "Freya", "Goran", "Hana", "Ines", "Jonas"];
const LAST = ["Abel", "Brandt", "Castro", "Dorn", "Evans", "Fuchs", "Grau", "Holm", "Ivers", "Jensen"];
const TEAMS = ["Office", "Workshop"];
/** 200 invented names. */
const NAMES = TEAMS.flatMap((team) => FIRST.flatMap((first) => LAST.map((last) => `${first} ${last}, ${team}`)));

function More({ onChoose }: { onChoose: (what: string) => void }) {
  return (
    <Menu.Root>
      <Menu.Trigger id="more">More for this page</Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner sideOffset={4}>
          <Menu.Popup className="popup">
            {["Rename", "Move to another folder", "Copy the link", "Put into the trash"].map((what) => (
              <Menu.Item key={what} className="item" onClick={() => onChoose(what)}>
                {what}
              </Menu.Item>
            ))}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}

function Who() {
  const { contains } = Combobox.useFilter();
  const [typed, setTyped] = useState("");
  const [chosen, setChosen] = useState<string | null>(null);
  const isWhole = typed === chosen;
  const found = isWhole ? NAMES : NAMES.filter((name) => contains(name, typed));
  return (
    <Combobox.Root
      items={NAMES}
      filteredItems={found}
      value={chosen}
      onValueChange={setChosen}
      inputValue={typed}
      onInputValueChange={setTyped}
      autoHighlight
    >
      <label htmlFor="who">Who should know this</label>
      <Combobox.Input id="who" placeholder="Search for a person" />
      <Combobox.Portal>
        <Combobox.Positioner sideOffset={4}>
          <Combobox.Popup className="popup">
            <Combobox.Status className="note">
              {found.length === 1 ? "1 person" : `${found.length} people`}
            </Combobox.Status>
            <Combobox.List className="list">
              {(name: string) => (
                <Combobox.Item key={name} value={name} className="item">
                  {name}
                </Combobox.Item>
              )}
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  );
}

function Parts() {
  const [did, setDid] = useState("Nothing yet");
  return (
    <CSPProvider disableStyleElements>
      <h1>A menu and a search box</h1>
      <More onChoose={setDid} />
      <p id="did" role="status">
        {did}
      </p>
      <Who />
      <button type="button" id="after">
        Done
      </button>
    </CSPProvider>
  );
}

const main = document.getElementById("main");
if (main) createRoot(main).render(<Parts />);
