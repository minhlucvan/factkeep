import { useState, type RefObject } from "react";

import type { Saying } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Sign } from "../../design/signs.tsx";
import type { Stand } from "../harness/index.ts";
import { nameOf } from "../words.ts";

export type Says = (says: Saying) => Promise<boolean>;

/** The one button that ends its work, or lets it go on. */
export function Halting({ stand, needsWord, isSending, onSay }: { stand: Stand; needsWord: boolean; isSending: boolean; onSay: Says }) {
  if (stand.is === "stopping" || stand.is === "closing")
    return (
      <button type="button" className="button line stops" disabled>
        <Sign name="stop" />
        Stopping
      </button>
    );
  if (stand.is === "stopped" || (stand.is === "itself" && needsWord))
    return (
      <Button kind="main" disabled={isSending} onClick={() => void onSay({ go_on: {} })}>
        Let it go on
      </Button>
    );
  if (stand.is !== "work" && stand.is !== "ready" && stand.is !== "away") return null;
  return (
    <button type="button" className="button line stops" disabled={isSending} title="It ends all that it started, and gives its task back" onClick={() => void onSay({ stop: {} })}>
      <Sign name="stop" />
      Stop
    </button>
  );
}

/** Turns an agent off for good, after one more question. */
export function TurnOff({ back, agent, computer, isOpen, onOpen, onSay }: { back: RefObject<HTMLButtonElement | null>; agent: string; computer: string | undefined; isOpen: boolean; onOpen: (isOpen: boolean) => void; onSay: Says }) {
  const [isSending, setSending] = useState(false);
  const turn = async () => {
    setSending(true);
    await onSay({ off: {} });
    setSending(false);
    onOpen(false);
  };
  return (
    <Dialog back={back} name={`Turn ${nameOf(agent)} off?`} isOpen={isOpen} onOpen={onOpen}>
      <p>
        It ends all that it started and gives its task back. You cannot turn it on from here: somebody has to do that at {computer ? <>“<bdi>{computer}</bdi>”</> : "its computer"}.
      </p>
      <div className="acts deep-ask">
        <button type="button" className="button line stops" disabled={isSending} onClick={() => void turn()}>
          Turn it off
        </button>
        <Button onClick={() => onOpen(false)}>Leave it on</Button>
      </div>
    </Dialog>
  );
}
