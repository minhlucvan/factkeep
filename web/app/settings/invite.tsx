import { useState } from "react";

import type { KeyMade, Offered } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Setting } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Secret } from "../../design/secret.tsx";
import { ADMIN, keyOfPerson, useEveryone, type One } from "../people/index.tsx";
import { AGENTS, AT_WORK, MEMBERS, OFFERED, TODAY } from "../questions.ts";
import { agentLine } from "./lines.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";

/** Someone new, whoever it is, in one window: a person, an agent that is still to be described, or one that is there. */
export function Invite({ onClose }: { onClose: () => void }) {
  const { me } = useSpace();
  const { all, hasAdmin } = useEveryone();
  const { tell, say } = useTelling();
  const [asks, setAsks] = useState<"person" | "agent">();
  if (asks === "person") return <NewPerson all={all ?? []} onClose={onClose} />;
  if (asks === "agent") return <NewAgent hasAdmin={hasAdmin} onClose={onClose} />;
  const isManager = me.role === "manage";
  const line = agentLine(location.origin, me.workspace);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(line);
      onClose();
      say({ says: "The line is copied. Paste it into your agent. It shows you a code, and you let it in here." });
    } catch {
      tell(`The browser did not allow it. The line is: ${line}`);
    }
  };
  return (
    <Dialog name="Invite" isOpen onOpen={onClose}>
      <Invites all={all} isManager={isManager} mayApprove={me.role === "approve" || isManager} onClose={onClose} onAsk={setAsks} onCopy={() => void copy()} />
    </Dialog>
  );
}

/** The ways to come in. One that this person cannot take, or that does not work now, is not there. */
export function Invites({ all, isManager, mayApprove = false, onClose, onAsk, onCopy }: { all: readonly One[] | undefined; isManager: boolean; mayApprove?: boolean; onClose: () => void; onAsk: (who: "person" | "agent") => void; onCopy: () => void }) {
  const admin = all?.find(({ name }) => name === ADMIN)?.line;
  const canPrepare = mayApprove && admin?.approved && admin.stands !== "out";
  // Behind its wall it can hand in texts and no folder, and a handbook is a folder.
  const isAlone = Boolean(admin?.seat.runs);
  return (
    <>
      {isManager && (
        <Setting name="A person" says="You make a key for them, and give it to them">
          <Button kind="main" disabled={!all} onClick={() => onAsk("person")}>
            Make a key
          </Button>
        </Setting>
      )}
      {canPrepare && <Offers onClose={onClose} />}
      {canPrepare && !isAlone && (
        <Setting name="An agent" says="Say what it is for. You read its handbook before it begins.">
          <Button onClick={() => onAsk("agent")}>Describe it</Button>
        </Setting>
      )}
      <Setting name="An agent you already have" says="Copy one line, and paste it into Claude Code or Codex">
        <Button onClick={onCopy}>Copy the line</Button>
      </Setting>
    </>
  );
}

/** The agents that come with the program. admin came with the space. Whoever takes one reads its handbook next. */
function Offers({ onClose }: { onClose: () => void }) {
  const space = useSpace();
  const { all } = useEveryone();
  const { tell } = useTelling();
  const { go } = useGoing();
  const offers = useAnswer<Offered>(OFFERED).value?.offers ?? [];
  const take = async (offer: string) => {
    try {
      const { key } = await space.act<{ key: string }>("/v1/do/offer.take", { offer, name: offer }, [AT_WORK, AGENTS, TODAY]);
      onClose();
      go(`/w/${key}`);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  return offers
    .filter(({ name }) => `agents/${name}` !== ADMIN && !all?.some((one) => one.name === `agents/${name}`))
    .map(({ name, about }) => (
      <Setting key={name} name={`A ${name}`} says={`${about}.`}>
        <Button onClick={() => void take(name)}>Read its handbook</Button>
      </Setting>
    ));
}

function NewAgent({ onClose, hasAdmin }: { onClose: () => void; hasAdmin: boolean }) {
  const space = useSpace();
  const { say } = useTelling();
  const ask = async (what: string) => {
    const goal = `Prepare an agent that takes care of this:\n\n${what}\n\nWrite its handbook. A person reads it and decides whether it comes in.`;
    await space.act("/v1/do/task.assign", { tasks: [{ name: "prepare-an-agent", title: `Prepare an agent: ${what}`, goal, for: ADMIN }] }, [AT_WORK, TODAY]);
    onClose();
    say({ says: hasAdmin ? "admin prepares it. Its handbook then waits for your yes." : "It waits for admin, which does not work now. Start admin on its page." });
  };
  return (
    <Dialog name="Describe an agent" isOpen onOpen={onClose}>
      <OneLine name="What should it take care of?" placeholder="For example: our releases" button="Let admin prepare it" onSend={ask} />
    </Dialog>
  );
}

function NewPerson({ onClose, all }: { onClose: () => void; all: readonly One[] }) {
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
      <Dialog name="Add a person" says="They see this space at first. In the list you then choose what they may do." isOpen onOpen={onClose}>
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
