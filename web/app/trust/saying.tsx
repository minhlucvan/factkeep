import { useState, type ReactNode } from "react";

import type { MandateAsked } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { AT_WORK, MANDATES, TODAY } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";

export const BACK = { name: "Policies and mandates", to: "/trust" };
/** So long a wish may be. */
const MOST = 1_000;

/** One line in the words of a person, for an agent. `change` is the mandate that should be different. */
export function Wish({ name, hint, change, touches = [], isFirst = false, children }: { name: string; hint: string; change?: string; touches?: readonly string[]; isFirst?: boolean; children: (made: MandateAsked) => ReactNode }) {
  const space = useSpace();
  const [words, setWords] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const [made, setMade] = useState<MandateAsked>();
  const send = async () => {
    if (!words.trim() || isSending || made) return;
    setSending(true);
    try {
      setMade(await space.act<MandateAsked>("/v1/do/mandate.ask", { words: words.trim(), ...(change !== undefined && { change }) }, [MANDATES, AT_WORK, TODAY, ...touches]));
    } catch (error) {
      setWhy(whyOf(error));
    }
    setSending(false);
  };
  return (
    <form
      className="ask"
      onSubmit={(event) => {
        event.preventDefault();
        void send();
      }}
    >
      <div className="q">
        <Sign name="pen" />
        <input
          aria-label={name}
          aria-invalid={why !== "" || undefined}
          placeholder={hint}
          autoComplete="off"
          autoFocus={isFirst}
          maxLength={MOST}
          readOnly={made !== undefined}
          value={words}
          onChange={(event) => {
            setWords(event.target.value);
            setWhy("");
          }}
        />
        {!made && (
          <button type="submit" className="solid" disabled={isSending}>
            Send
          </button>
        )}
      </div>
      {why && <p role="alert">{why}</p>}
      {made && (
        <div className="ans" role="status">
          {children(made)}
        </div>
      )}
    </form>
  );
}

function TaskOf({ made }: { made: MandateAsked }) {
  const { href, onOpen } = useGoing().link(taskAddress(made.task));
  return (
    <a href={href} onClick={onOpen}>
      Look at the task
    </a>
  );
}

/** A new mandate begins with a sentence. An agent makes it, and nothing happens before a yes. */
export function Saying() {
  const title = "What may happen without asking you?";
  return (
    <Page look={LOOKS.trust} title={title} short="New mandate" way={[BACK]}>
      <div className="tiptap">
        <p className="soft">Say it in your own words. An agent makes a mandate of it. Nothing happens before your yes.</p>
        <Wish name={title} hint="Such as: take over prices from our suppliers, if they move by less than a fifth" isFirst>
          {(made) => (
            <>
              <p>{made.for ? `${nameOf(made.for)} got it as a task.` : "No agent of this space can do it now. Your sentence is kept as a task, and nothing happens by itself."}</p>
              <p className="soft">
                {made.for ? "You find the mandate under “Waits for you” when it is ready. You can close this page. " : "The first agent that can takes it. "}
                <TaskOf made={made} />
              </p>
            </>
          )}
        </Wish>
      </div>
    </Page>
  );
}
