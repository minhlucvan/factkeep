import { useState } from "react";

import { Button } from "../../design/button.tsx";
import { TODAY } from "../questions.ts";
import { Grows } from "../tasks/index.tsx";
import { useSpace, useTelling, useWords } from "../using.tsx";
import { whyOf } from "../words.ts";

type Own = {
  /** What is decided on, in the words of the page, such as the title of a tip. */
  name: string;
  about: string;
  version: number;
  mayYes: boolean;
  mayNo: boolean;
  /** What stands on the button for a yes, if a plain one does not say enough. */
  yes?: string;
  /** The question that shows it. */
  question: string;
};

/** Yes or no to the version whose words stand above it. A no needs a sentence, so that its writer can do better. */
export function Judge({ name, about, version, mayYes, mayNo, yes = "Say yes", question }: Own) {
  const space = useSpace();
  const { tell, say } = useTelling();
  const [words, type] = useWords(about, `no ${version}`);
  // What someone typed must not be out of sight.
  const [isOpen, setOpen] = useState(words !== "");
  const [isSending, setSending] = useState(false);
  const decide = async (act: "approve" | "refuse") => {
    if (act === "refuse" && !words.trim()) return tell("Say what is wrong, so that its writer can do better.");
    setSending(true);
    try {
      await space.act("/v1/team/review", { key: about, saw: version, act, text: act === "refuse" ? words : "" }, [question, TODAY]);
      type("");
      setOpen(false);
      // What was missing before is there now.
      tell("");
      say({ says: act === "approve" ? `You said yes to “${name}”.` : `You said no to “${name}”.` });
      // The button goes away, and the keyboard would go with it.
      document.getElementById("main")?.focus({ preventScroll: true });
    } catch (error) {
      tell(whyOf(error));
      space.answers.again(question);
    }
    setSending(false);
  };
  if (!mayYes && !mayNo) return null;
  const which = `version ${version} of ${name}`;
  return (
    <div className="judge">
      {mayNo && isOpen && (
        <Grows label={`What is wrong with ${which}?`} hint="Say what is wrong" words={words} type={type} autoFocus maxLength={10_000} />
      )}
      <div className="judge-acts">
        {mayYes && !isOpen && (
          <Button kind="main" disabled={isSending} aria-label={`${yes} to ${which}`} onClick={() => void decide("approve")}>
            {yes}
          </Button>
        )}
        {mayNo && (
          <Button kind={isOpen ? "main" : "line"} disabled={isSending} aria-label={`Say no to ${which}`} onClick={() => (isOpen ? void decide("refuse") : setOpen(true))}>
            Say no
          </Button>
        )}
        {isOpen && (
          <Button kind="quiet" onClick={() => setOpen(false)}>
            Leave it
          </Button>
        )}
      </div>
    </div>
  );
}
