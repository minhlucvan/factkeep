import { useCallback, useMemo, useRef, useState } from "react";

import type { Assigned, NewTask, Task } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { Sign } from "../../design/signs.tsx";
import { taskAddress } from "../journal/index.tsx";
import { JOB_WORDS, NewJob } from "../new-job.tsx";
import { AT_WORK, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { nameOf, placeName, whyOf } from "../words.ts";
import { again, taskOfWords, type Given } from "./asked.ts";
import { PageOfMenu, WhoMenu } from "./choosing.tsx";
import { doerName } from "./people.ts";

/** So long a title may be. */
const MOST = 200;

/** Makes a task, and goes to its page. */
function useAsking(): (task: NewTask) => Promise<void> {
  const space = useSpace();
  const { say } = useTelling();
  const { go } = useGoing();
  return async (task) => {
    try {
      const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: [task] }, [AT_WORK, TODAY]);
      say({ says: "The task is made." });
      go(taskAddress(made.tasks[0] ?? ""));
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
}

type Own = { agent: string | null; page?: string | null; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void };

/** What someone wants done, in their own words. For the team that is a job with a plan. Work for one agent, or a small task
 * for a person, has short choices below the words: who does it, until when and on which page. */
export function GiveWork({ agent, page = null, at, isOpen, onClose }: Own) {
  const back = useMemo(() => ({ get current() { return at(); } }), [at]);
  return (
    <Dialog back={back} name={agent ? `Give work to ${nameOf(agent)}` : "New task"} {...(agent && { says: "Say what you want, in your own words." })} isOpen={isOpen} onOpen={onClose}>
      {agent ? <Asking agent={agent} page={page} onClose={onClose} /> : <ForTeam page={page} onClose={onClose} />}
    </Dialog>
  );
}

/** One box at a time. What was typed goes along, so nobody writes it twice. */
function ForTeam({ page, onClose }: { page: string | null; onClose: () => void }) {
  const { words } = useSpace();
  const [isSmall, setSmall] = useState(false);
  if (isSmall) return <Asking agent={null} page={page} isFocused onClose={onClose} />;
  const turn = () => {
    const typed = words.at(...JOB_WORDS);
    if (typed.trim() && !words.at("give ", "words").trim()) {
      words.type("give ", "words", typed);
      words.type(...JOB_WORDS, "");
    }
    setSmall(true);
  };
  return (
    <>
      <NewJob below={page ?? ""} onBegun={onClose} />
      <div className="small-task">
        <Button kind="quiet" onClick={turn}>
          A small task, without a plan
        </Button>
      </div>
    </>
  );
}

function Asking({ agent, page, isFocused = false, onClose }: { agent: string | null; page: string | null; isFocused?: boolean; onClose: () => void }) {
  const { me } = useSpace();
  const ask = useAsking();
  const [given, setGiven] = useState<Given>({ who: agent, page, until: null });
  const [pageName, setPageName] = useState(page ? placeName(page) : "No page");
  // What was typed is still there when the window closes and opens again.
  const [words, setWords] = useWords(`give ${agent ?? ""}`, "words");
  const [why, setWhy] = useState("");
  const isSending = useRef(false);
  const send = async () => {
    if (isSending.current) return;
    if (!words.trim()) return setWhy("Say first what you want.");
    isSending.current = true;
    try {
      await ask(taskOfWords(words, given));
      setWords("");
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    }
    isSending.current = false;
  };
  return (
    <form
      className="give"
      onSubmit={(event) => {
        event.preventDefault();
        void send();
      }}
    >
      <textarea
        rows={4}
        autoFocus={isFocused}
        aria-label="What you want"
        aria-invalid={why !== "" || undefined}
        placeholder="Compare the stock with last year, and tell me what is low."
        value={words}
        onChange={({ target }) => {
          setWords(target.value);
          setWhy("");
        }}
        onKeyDown={(event) => {
          if (event.key !== "Enter" || !(event.metaKey || event.ctrlKey) || event.nativeEvent.isComposing) return;
          event.preventDefault();
          void send();
        }}
      />
      {why && <p role="alert">{why}</p>}
      <div className="acts">
        <WhoMenu
          at={given.who}
          onChoose={(who) => setGiven({ ...given, who })}
          trigger={
            <button type="button" className="button line">
              <Sign name="person" />
              {given.who === null ? "Whoever fits" : doerName(given.who, me.name)}
            </button>
          }
        />
        <label className="button line date">
          <Sign name="calendar" />
          <span className="unseen">Until</span>
          {!given.until && <span aria-hidden="true">No date</span>}
          <input type="date" data-empty={!given.until || undefined} value={given.until ?? ""} onChange={({ target }) => setGiven({ ...given, until: target.value || null })} />
        </label>
        <PageOfMenu
          at={given.page}
          onChoose={(page, name) => {
            setGiven({ ...given, page });
            setPageName(name);
          }}
          trigger={
            <button type="button" className="button line">
              <Sign name="folder" />
              {pageName}
            </button>
          }
        />
        <Button kind="main" isSubmit>
          Give it
        </Button>
      </div>
    </form>
  );
}

/** The button for a new task, with its window. `isOpen` is for whoever comes to make one. */
export function NewWork({ page = null, isOpen: isFirst = false, isQuiet = false }: { page?: string | null; isOpen?: boolean; isQuiet?: boolean }) {
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const at = useCallback(() => button.current, []);
  const [isOpen, setOpen] = useState(isFirst);
  if (me.role === "read") return null;
  return (
    <>
      <Button ref={button} kind={isQuiet ? "quiet" : "main"} aria-haspopup="dialog" onClick={() => setOpen(true)}>
        <Sign name="plus" />
        New task
      </Button>
      <GiveWork agent={null} page={page} at={at} isOpen={isOpen} onClose={() => setOpen(false)} />
    </>
  );
}

/** The same work once more, perhaps in other words. */
export function OnceMore({ task }: { task: Task }) {
  const ask = useAsking();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <Button ref={button} kind="quiet" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        Ask for it again
      </Button>
      <OneLine name="What should be done?" hint="One line" most={MOST} before={task.title} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} onSend={(words) => ask(again(task, words))} />
    </>
  );
}
