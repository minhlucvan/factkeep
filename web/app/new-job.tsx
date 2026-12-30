import { useState } from "react";

import { begin, type JobShown } from "../client/jobs.ts";
import { Box } from "./box.tsx";
import { taskAddress } from "./journal/index.tsx";
import { AT_WORK, TODAY } from "./questions.ts";
import { useGoing, useSpace, useWords } from "./using.tsx";
import { whyOf } from "./words.ts";

/** Where the words lie that nobody sent yet. */
export const JOB_WORDS = ["new job", "words"] as const;

/** The box for a job. The words become a task for the team, and an agent writes a plan before anything else. `below` is the
 * page where it goes. */
export function NewJob({ below, onBegun }: { below: string; onBegun?: () => void }) {
  const space = useSpace();
  const { go } = useGoing();
  const [words, setWords] = useWords(...JOB_WORDS);
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const send = async () => {
    if (isSending) return;
    if (!words.trim()) return setWhy("Say first what you need.");
    setSending(true);
    try {
      const { path, body } = begin(words, below);
      const { task } = await space.act<JobShown>(path, body, [AT_WORK, TODAY]);
      setWords("");
      onBegun?.();
      go(taskAddress(task));
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Box
      words={words}
      onWords={(now) => {
        setWords(now);
        setWhy("");
      }}
      why={why}
      isSending={isSending}
      onSend={() => void send()}
    />
  );
}
