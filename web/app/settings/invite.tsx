import { useState } from "react";

import type { KeyMade } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Secret } from "../../design/secret.tsx";
import { keyOfPerson, useEveryone, type One } from "../people/index.tsx";
import { MEMBERS } from "../questions.ts";
import { useSpace } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";

/** A person who comes in. A new agent has a page of its own. */
export function Invite({ onClose }: { onClose: () => void }) {
  const { all } = useEveryone();
  return <NewPerson all={all} onClose={onClose} />;
}

function NewPerson({ onClose, all }: { onClose: () => void; all: readonly One[] | undefined }) {
  const space = useSpace();
  const [made, setMade] = useState<{ name: string; secret: string }>();
  const add = async (words: string) => {
    const name = keyOfPerson(words);
    if (!name) throw new Error("Use letters from a to z, or numbers.");
    // Before the list came nobody knows whether the name is free.
    if (!all) throw new Error("The list of members did not come yet. Try it again.");
    if (all.some((one) => one.name === name)) throw new Error("This name is taken. Choose another one.");
    // It only sees at first. Whatever more it may do is a choice of its own.
    const { secret } = await space.act<KeyMade>("/v1/do/key.add", { name, role: "read" }, [MEMBERS]);
    setMade({ name: nameOf(name), secret });
  };
  if (!made) {
    return (
      <Dialog name="Invite a person" says="They see this space at first. In the list you then choose what they may do." isOpen onOpen={onClose}>
        <OneLine name="Their name" button="Make a key for them" onSend={add} />
      </Dialog>
    );
  }
  return (
    <Dialog isHeld name={`The key for ${made.name}`} says={`Give it to ${made.name} in a private way. With it they sign in at ${location.origin}/sign-in. Nobody can see it again, also not here.`} isOpen onOpen={onClose}>
      <Secret
        name={`The key for ${made.name}`}
        words={made.secret}
        onDone={onClose}
      />
    </Dialog>
  );
}

function OneLine({ name, button, onSend }: { name: string; button: string; onSend: (words: string) => Promise<void> }) {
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
