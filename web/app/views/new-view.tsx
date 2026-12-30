import { useState } from "react";

import type { Agents, Assigned, AtWork } from "../../client/shapes.ts";
import { Dialog } from "../../design/dialog.tsx";
import { Sign } from "../../design/signs.tsx";
import { Box } from "../box.tsx";
import { namedIn, withoutName } from "../brief.ts";
import { AGENTS, AT_WORK, TODAY } from "../questions.ts";
import { takeTasks } from "../tasks/asked.ts";
import { useAnswer, useSpace, useWords } from "../using.tsx";
import { letters, whyOf } from "../words.ts";
import { addressFor, askFor } from "./making.ts";

/** The agents that can make a view for this person. Nobody asks for one without them. */
export function useMakers(isOn = true): readonly string[] {
  const mayAsk = useSpace().me.role !== "read" && isOn;
  const { value: agents } = useAnswer<Agents>(mayAsk ? AGENTS : null);
  const { value: work } = useAnswer<AtWork>(mayAsk ? AT_WORK : null);
  return mayAsk && agents && work ? takeTasks(agents.agents, work.agents) : [];
}

/** The window in which a person says what they want to see. It is that of a new page, with the same box. */
export function NewView({ makers, touches, onAsked, onClose }: { makers: readonly string[]; touches: readonly string[]; onAsked: (view: string) => void; onClose: () => void }) {
  const space = useSpace();
  const [words, setWords] = useWords("new view", "words");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const send = async () => {
    if (isSending) return;
    const said = withoutName(words);
    if (!said) return setWhy("Say first what you want to see.");
    const who = namedIn(words, makers);
    if (who === null) return setWhy("No agent has the name at the beginning. Type @ to see all of them.");
    const view = addressFor(said, letters(4));
    setSending(true);
    try {
      await space.act<Assigned>("/v1/do/task.assign", { tasks: [askFor(said, view, { who: who ?? null, isNew: true })] }, [AT_WORK, TODAY, ...touches]);
      setWords("");
      onAsked(view);
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog isWide name="New view" isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <Box
        name="What do you want to see?"
        hint="Say it in your own words. Numbers, a table or a chart."
        words={words}
        onWords={(now) => {
          setWords(now);
          setWhy("");
        }}
        why={why}
        isSending={isSending}
        onSend={() => void send()}
      />
    </Dialog>
  );
}

/** The line below the views that opens it, as "New page" stands below pages. */
export function AddView({ touches }: { touches: readonly string[] }) {
  const makers = useMakers();
  const [isOpen, setOpen] = useState(false);
  if (!makers.length) return null;
  const close = () => setOpen(false);
  return (
    <>
      <button type="button" className="part-new" aria-haspopup="dialog" onClick={() => setOpen(true)}>
        <Sign name="plus" />
        New view
      </button>
      {isOpen && <NewView makers={makers} touches={touches} onAsked={close} onClose={close} />}
    </>
  );
}
