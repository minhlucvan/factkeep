import { useRef, useState, type RefObject } from "react";

import type { SpaceMade, Spaces } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Tile } from "../../design/tile.tsx";
import { LOOKS } from "../looks.ts";
import { SPACES } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { MAY, nameOf, whyOf } from "../words.ts";

/** What a person seldom goes to. */
const SELDOM = [
  ["/start", "Start"],
  ["/", "Board"],
  ["/artifacts", "Artifacts"],
  ["/agents", "Agents"],
  ["/tips", "Tips"],
  ["/plugins", "Plugins"],
  ["/activity", "Activity"],
] as const;

/** The name of the space, and behind it who one is, the other places and the other spaces. */
export function Account() {
  const space = useSpace();
  const { me } = space;
  const { link } = useGoing();
  const { tell } = useTelling();
  const [asks, setAsks] = useState<"nothing" | "new space" | "sign out">("nothing");
  const button = useRef<HTMLButtonElement>(null);
  // Known before it opens: a row that comes in above the marked one leaves two of them marked.
  const { value } = useAnswer<Spaces>(SPACES);

  const signOut = async () => {
    // Whatever the server says, this tab forgets.
    await space.act("/sign-out", {}, []).catch(() => undefined);
    space.access.leave("signed out");
    location.assign("/");
  };
  const askFirst = async () => ((await space.access.unsaved()) ? setAsks("sign out") : signOut());

  const groups: MenuGroup[] = [
    {
      name: "Spaces",
      items: [
        // Another space is another page: nothing of this one may stay in memory.
        ...(value?.spaces ?? []).map(({ address, name, role }) => ({ id: `/s/${address}`, name, says: MAY[role], href: `/s/${address}/pages`, isChosen: address === me.workspace })),
        ...(me.role === "manage" ? [{ id: "new space", name: "New space", sign: "plus" as const }] : []),
        { id: "key", name: "Add a space with a key", sign: "key" as const, href: "/sign-in" },
      ],
    },
    { items: SELDOM.map(([to, name]) => ({ id: to, name, href: link(to).href })) },
    // It is the last one, so that nobody presses it by mistake.
    { name: `${nameOf(me.name)} in ${me.title}`, items: [{ id: "sign out", name: "Sign out" }] },
  ];
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" className="space" title="Your account, and other places and spaces">
            <Tile look={LOOKS.space} />
            <span className="name">{me.title}</span>
          </button>
        }
        groups={groups}
        onOpen={(isOpen) => {
          if (!isOpen) space.answers.again(SPACES);
        }}
        onChoose={(id, event) => {
          if (id === "new space") setAsks("new space");
          else if (id === "sign out") void askFirst().catch((error: unknown) => tell(whyOf(error)));
          else if (SELDOM.some(([to]) => to === id)) link(id).onOpen(event);
        }}
      />
      <NewSpace isOpen={asks === "new space"} onClose={() => setAsks("nothing")} back={button} />
      <Dialog
        back={button}
        name="Sign out?"
        says="Something that you typed is not saved, here or in another tab. It is lost when you sign out."
        isOpen={asks === "sign out"}
        onOpen={() => setAsks("nothing")}
      >
        <Button kind="main" onClick={() => void signOut()}>
          Sign out
        </Button>
      </Dialog>
    </>
  );
}

function NewSpace({ isOpen, onClose, back }: { isOpen: boolean; onClose: () => void; back: RefObject<HTMLButtonElement | null> }) {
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

function Secret({ words, onDone }: { words: string; onDone: () => void }) {
  const holder = useRef<HTMLInputElement>(null);
  const [said, setSaid] = useState("");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(words);
      setSaid("The key is copied.");
    } catch {
      holder.current?.select();
      setSaid("The browser did not allow it. The key is selected: copy it yourself.");
    }
  };
  return (
    <>
      <Box ref={holder} name="Your key" isNameSeen={false} readOnly value={words} onFocus={(event) => event.target.select()} />
      <p role="status" className="soft">
        {said}
      </p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy the key
        </Button>
        <Button onClick={onDone}>I have it</Button>
      </div>
    </>
  );
}
