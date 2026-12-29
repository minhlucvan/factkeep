import { useEffect, useRef, useState } from "react";

import type { Role } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Avatar, Setting } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { coloursNow, otherColours, setColours } from "../look.ts";
import { useOpening, useSpace, useTelling } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";

/** Who one is, at the foot of the side list: the settings, light or dark, the keys, and the way out. */
export function Me() {
  const { me } = useSpace();
  const { settings } = useOpening();
  const [isAsking, setAsking] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const [hasKeys, setKeys] = useState(false);
  const signOut = useSignOut(() => setAsking(true));
  useEffect(() => {
    const listen = (event: KeyboardEvent) => {
      if (event.key !== "?" || event.metaKey || event.ctrlKey || event.altKey || isWriting(event.target)) return;
      event.preventDefault();
      setKeys(true);
    };
    document.addEventListener("keydown", listen);
    return () => document.removeEventListener("keydown", listen);
  }, []);
  const name = nameOf(me.name);
  const groups: MenuGroup[] = [
    {
      items: [
        { id: "settings", name: "Settings", sign: "settings", hint: "⌘,", isLeading: true },
        { id: "colours", name: "Light or dark", sign: "sun" },
        { id: "keys", name: "Keys to know", sign: "text", hint: "?", isLeading: true },
      ],
    },
    { items: [{ id: "out", name: "Sign out", sign: "out" }] },
  ];
  return (
    <div className="row me">
      <Menu
        trigger={
          <button ref={button} type="button" className="go" title="You: settings, colours, keys, sign out">
            <Avatar name={name} />
            <b>{name}</b>
          </button>
        }
        head={
          <>
            <Avatar name={name} />
            <span>
              <b>{name}</b>
              <small>{`${HERE[me.role]} ${me.title}`}</small>
            </span>
          </>
        }
        groups={groups}
        onChoose={(id) => {
          if (id === "settings") settings();
          else if (id === "colours") setColours(otherColours(coloursNow(), matchMedia("(prefers-color-scheme: dark)").matches));
          else if (id === "keys") setKeys(true);
          else signOut.first();
        }}
      />
      <SignButton sign="settings" name="Settings" onClick={() => settings()} />
      <Dialog back={button} name="Keys to know" isOpen={hasKeys} onOpen={setKeys}>
        {KEYS.map(([key, says]) => (
          <Setting key={key} name={says}>
            <kbd>{key}</kbd>
          </Setting>
        ))}
      </Dialog>
      <SignOut back={button} isOpen={isAsking} onClose={() => setAsking(false)} onOut={signOut.now} />
    </div>
  );
}

/** What this person may do, before the name of the space. */
const HERE: Record<Role, string> = { read: "sees", work: "writes in", approve: "says yes in", manage: "looks after" };

const KEYS = [
  ["⌘K", "Find, or do something"],
  ["⌘\\", "Side list"],
  ["⌘,", "Settings"],
  ["⌘ click", "Open in a tab"],
  ["/", "Blocks, in a text"],
  ["@", "A page, a person, an agent"],
  ["Esc", "Close what is open"],
] as const;

const isWriting = (at: EventTarget | null): boolean => at instanceof HTMLElement && (at.isContentEditable || at.matches("input, textarea, select"));

/** Signs out, and asks first if words would be lost. */
export function useSignOut(onAsk: () => void): { first: () => void; now: () => void } {
  const space = useSpace();
  const { tell } = useTelling();
  const now = async () => {
    // Whatever the server says, this tab forgets.
    await space.act("/sign-out", {}, []).catch(() => undefined);
    space.access.leave("signed out");
    location.assign("/");
  };
  const first = async () => ((await space.access.unsaved()) ? onAsk() : now());
  return { first: () => void first().catch((error: unknown) => tell(whyOf(error))), now: () => void now() };
}

export const SignOut = ({ back, isOpen, onClose, onOut }: { back: React.RefObject<HTMLElement | null>; isOpen: boolean; onClose: () => void; onOut: () => void }) => (
  <Dialog back={back} name="Sign out?" says="Something that you typed is not saved, here or in another tab. It is lost when you sign out." isOpen={isOpen} onOpen={onClose}>
    <Button kind="main" onClick={onOut}>
      Sign out
    </Button>
  </Dialog>
);
