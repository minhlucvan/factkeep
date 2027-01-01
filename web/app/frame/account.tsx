import { useRef } from "react";

import type { Spaces } from "../../client/shapes.ts";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { LOOKS } from "../looks.ts";
import { SPACES } from "../questions.ts";
import { useAnswer, useGoing, useOpening, useSpace } from "../using.tsx";
import { MAY } from "../words.ts";

/** The name of the space, and behind it the other spaces and what belongs to this one. */
export function Account() {
  const space = useSpace();
  const { me } = space;
  const { settings } = useOpening();
  const { go } = useGoing();
  const button = useRef<HTMLButtonElement>(null);
  // Known before it opens: a row that comes in above the marked one leaves two of them marked.
  const { value } = useAnswer<Spaces>(SPACES);
  const groups: MenuGroup[] = [
    {
      name: "Your spaces",
      // Another space is another page: nothing of this one may stay in memory.
      items: (value?.spaces ?? []).map(({ address, name, role }) => ({ id: `/s/${address}`, name, sign: "home" as const, says: MAY[role], href: `/s/${address}/today`, isChosen: address === me.workspace })),
    },
    {
      items: [
        { id: "settings", name: "Settings of this space", sign: "settings", isLeading: true },
        ...(me.role === "manage" ? [{ id: "members", name: "Invite a person", sign: "people" as const, isLeading: true }] : []),
      ],
    },
    {
      items: [
        ...(me.role === "manage" ? [{ id: "new", name: "New space", sign: "plus" as const }] : []),
        { id: "key", name: "Add one with a key", sign: "key", href: "/sign-in" },
      ],
    },
  ];
  return (
    <Menu
      trigger={
        <button ref={button} type="button" className="nav space" title="This space, and your other spaces">
          <Tile look={LOOKS.space} />
          <b>{me.title}</b>
          <span className="soft">
            <Sign name="open" />
          </span>
        </button>
      }
      groups={groups}
      onOpen={(isOpen) => {
        if (!isOpen) space.answers.again(SPACES);
      }}
      onChoose={(id) => {
        if (id === "new") go("/create-space");
        else if (id === "settings") settings("space");
        else if (id === "members") settings("members");
      }}
    />
  );
}
