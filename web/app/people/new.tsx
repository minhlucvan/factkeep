import { useRef, useState, type RefObject } from "react";

import type { KeyMade } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { Secret } from "../../design/secret.tsx";
import { AT_WORK, MEMBERS, TODAY } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import { ADMIN, type One } from "./everyone.ts";
import { keyOfPerson } from "./names.ts";

type Asked = "agent" | "person";

/** Someone new. admin writes the handbook of an agent, and a person gets a key. Who may do neither sees no button. */
export function New({ all, hasAdmin }: { all: readonly One[]; hasAdmin: boolean }) {
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const [asks, setAsks] = useState<Asked>();
  const admin = all.find(({ name }) => name === ADMIN)?.line;
  const items: MenuItem[] = [];
  if ((me.role === "approve" || me.role === "manage") && admin?.approved && admin.stands !== "out")
    items.push({ id: "agent", name: "Let admin prepare an agent", says: "You say what it is for, and read its handbook", sign: "agent" });
  if (me.role === "manage") items.push({ id: "person", name: "Add a person", says: "Then choose what they may do", sign: "person" });
  if (!items.length) return null;
  const own = { back: button, onClose: () => setAsks(undefined) };
  return (
    <div className="list-bar">
      <Menu
        trigger={
          <Button ref={button} kind="main">
            New
          </Button>
        }
        groups={[{ items }]}
        onChoose={(id) => setAsks(id as Asked)}
      />
      <NewAgent {...own} isOpen={asks === "agent"} hasAdmin={hasAdmin} />
      <NewPerson {...own} isOpen={asks === "person"} all={all} />
    </div>
  );
}

type Own = { isOpen: boolean; back: RefObject<HTMLButtonElement | null>; onClose: () => void };

function NewAgent({ isOpen, back, onClose, hasAdmin }: Own & { hasAdmin: boolean }) {
  const space = useSpace();
  const { say } = useTelling();
  const ask = async (what: string) => {
    const goal = `Prepare an agent that takes care of this:\n\n${what}\n\nWrite its handbook. A person reads it and decides whether it comes in.`;
    await space.act("/v1/do/task.assign", { tasks: [{ name: "prepare-an-agent", title: `Prepare an agent: ${what}`, goal, for: ADMIN }] }, [AT_WORK, TODAY]);
    onClose();
    say({ says: hasAdmin ? "admin prepares it. Its handbook then waits for your yes." : "It waits for admin, which does not work now. Start admin on its page." });
  };
  return (
    <Dialog back={back} name="Let admin prepare an agent" isOpen={isOpen} onOpen={onClose}>
      <OneLine name="What should it take care of?" placeholder="For example: our releases" button="Let admin prepare it" onSend={ask} />
    </Dialog>
  );
}

function NewPerson({ isOpen, back, onClose, all }: Own & { all: readonly One[] }) {
  const space = useSpace();
  const [made, setMade] = useState<{ name: string; secret: string }>();
  const add = async (words: string) => {
    const name = keyOfPerson(words);
    if (!name) throw new Error("Use letters from a to z, or numbers.");
    if (all.some((one) => one.name === name)) throw new Error("This name is taken. Choose another one.");
    // It only sees at first. Whatever more it may do is a choice of its own.
    const { secret } = await space.act<KeyMade>("/v1/do/key.add", { name, role: "read" }, [MEMBERS]);
    setMade({ name: nameOf(name), secret });
  };
  if (!made) {
    return (
      <Dialog back={back} name="Add a person" says="They see this space at first. In the list you then choose what they may do." isOpen={isOpen} onOpen={onClose}>
        <OneLine name="Their name" button="Make a key for them" onSend={add} />
      </Dialog>
    );
  }
  return (
    <Dialog isHeld back={back} name={`The key for ${made.name}`} says={`Give it to ${made.name} in a private way. With it they sign in at ${location.origin}/sign-in. Nobody can see it again, also not here.`} isOpen={isOpen} onOpen={onClose}>
      <Secret
        name={`The key for ${made.name}`}
        words={made.secret}
        onDone={() => {
          onClose();
          setMade(undefined);
        }}
      />
    </Dialog>
  );
}

function OneLine({ name, placeholder, button, onSend }: { name: string; placeholder?: string; button: string; onSend: (words: string) => Promise<void> }) {
  const [words, setWords] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const send = async () => {
    setSending(true);
    try {
      await onSend(words.trim());
    } catch (error) {
      setWhy(whyOf(error));
    }
    setSending(false);
  };
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (words.trim() && !isSending) void send();
      }}
    >
      <Box
        name={name}
        placeholder={placeholder}
        autoComplete="off"
        maxLength={100}
        value={words}
        says={why}
        isWrong={why !== ""}
        onChange={(event) => {
          setWords(event.target.value);
          setWhy("");
        }}
      />
      <Button kind="main" isSubmit disabled={isSending || !words.trim()}>
        {button}
      </Button>
    </form>
  );
}
