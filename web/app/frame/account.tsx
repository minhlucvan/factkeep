import { useRef, useState, type RefObject } from "react";

import type { SpaceMade, Spaces } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Secret } from "../../design/secret.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { LOOKS } from "../looks.ts";
import { SPACES } from "../questions.ts";
import { useAnswer, useGoing, useOpening, useSpace } from "../using.tsx";
import { MAY, whyOf } from "../words.ts";

/** The name of the space, and behind it the other spaces and what belongs to this one. */
export function Account() {
  const space = useSpace();
  const { me } = space;
  const { settings } = useOpening();
  const [isNew, setNew] = useState(false);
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
    <>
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
          if (id === "new") setNew(true);
          else if (id === "settings") settings("space");
          else if (id === "members") settings("members");
        }}
      />
      <NewSpace isOpen={isNew} onClose={() => setNew(false)} back={button} />
    </>
  );
}

export function NewSpace({ isOpen, onClose, back }: { isOpen: boolean; onClose: () => void; back: RefObject<HTMLButtonElement | null> }) {
  const space = useSpace();
  const { settle } = useGoing();
  const [name, setName] = useState("");
  const [why, setWhy] = useState("");
  const [made, setMade] = useState<SpaceMade>();
  const [isSending, setSending] = useState(false);
  const make = async () => {
    setSending(true);
    try {
      setMade(await space.act<SpaceMade>("/v1/spaces", { name: name.trim() }, [SPACES]));
      setName("");
      // With two spaces an address must say which one it means, also those that are on this page already.
      settle(space.me.workspace);
    } catch (error) {
      setWhy(whyOf(error));
    }
    setSending(false);
  };
  return made ? (
    <Dialog isHeld back={back} name="Your key" says={`This is your key for ${made.name}. Keep it in your password manager. Nobody can see it again, also not here.`} isOpen={isOpen} onOpen={onClose}>
      <Secret
        words={made.secret}
        onDone={() => {
          onClose();
          setMade(undefined);
        }}
      />
    </Dialog>
  ) : (
    <Dialog back={back} name="New space" isOpen={isOpen} onOpen={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void make();
        }}
      >
        <Box
          name="What is it called?"
          autoComplete="off"
          maxLength={100}
          value={name}
          says={why}
          isWrong={why !== ""}
          onChange={(event) => {
            setName(event.target.value);
            setWhy("");
          }}
        />
        <Button kind="main" isSubmit disabled={isSending || !name.trim()}>
          Make the space
        </Button>
      </form>
    </Dialog>
  );
}
