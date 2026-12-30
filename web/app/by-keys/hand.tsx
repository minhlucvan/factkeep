import { useEffect, useLayoutEffect, useRef, useState } from "react";

import type { Agents, Assigned, AtWork, MovedTask, Page, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { useAtNames } from "../at-names.tsx";
import { front } from "../front.ts";
import { toPage } from "../heights.ts";
import { useWhom } from "../page/whom.ts";
import { AGENTS, AT_WORK, pageOf, taskOf, TODAY } from "../questions.ts";
import { takeTasks } from "../tasks/asked.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { many, nameOf, whyOf } from "../words.ts";
import { isNobodyThere, workOf } from "./handed-over.ts";

/** So long the words may be. */
const MOST = 10_000;

/** Work that was just handed over. `to` is whom somebody named, and `isAlone` says that no agent runs that could take it. */
export type Handed = { task: string; to: string | undefined; isAlone: boolean };

/** One line at the lower edge in which work goes to the team, from wherever somebody is. `all` are the pages that go along,
 * by their names. */
export function Hand({ all, version, onClose, onMade }: { all: ReadonlyMap<string, string>; version: number | undefined; onClose: () => void; onMade: (made: Handed) => void }) {
  const space = useSpace();
  const [words, setWords] = useWords("", "hand work over");
  const [along, setAlong] = useState(all);
  const [about, setAbout] = useState(front.words);
  const [isOnlyHere, setOnlyHere] = useState(false);
  const [why, setWhy] = useState("");
  const isSending = useRef(false);
  const box = useRef<HTMLTextAreaElement>(null);
  const own = useRef<HTMLFormElement>(null);
  const [before] = useState(() => document.activeElement);

  const keys = [...along.keys()];
  const { value: page } = useAnswer<Page>(keys.length === 1 ? pageOf(keys[0]!, version) : null);
  const { value: agents } = useAnswer<Agents>(AGENTS);
  const { value: atWork } = useAnswer<AtWork>(AT_WORK);
  const { people } = useWhom();
  const who = [...people, ...takeTasks(agents?.agents ?? [], atWork?.agents ?? [])];
  const names = useAtNames({ words, setWords, who, input: box });

  useLayoutEffect(() => {
    const field = box.current;
    field?.focus();
    field?.setSelectionRange(field.value.length, field.value.length);
    const form = own.current;
    // Whoever closes it is where they were.
    return () => {
      if (!form?.contains(document.activeElement)) return;
      if (before instanceof HTMLElement && before.isConnected && before !== document.body) before.focus({ preventScroll: true });
      else toPage();
    };
  }, [before]);
  // It has room for as many lines as there are, up to what its style allows.
  useLayoutEffect(() => {
    const field = box.current;
    if (!field) return;
    field.rows = 1;
    while (field.rows < 8 && field.scrollHeight > field.clientHeight + 1) field.rows += 1;
  }, [words]);

  const send = async () => {
    const pages = keys.map((key) => ({ key, ...(keys.length === 1 && page && { version: page.version }) }));
    const work = workOf(words, { who, chosen: names.chosen.current, pages, isOnlyHere, about });
    if (!work || isSending.current) return;
    isSending.current = true;
    try {
      const { tasks } = await space.act<Assigned>("/v1/do/task.assign", { tasks: [work] }, [AT_WORK, TODAY]);
      setWords("");
      names.chosen.current.clear();
      onMade({ task: tasks[0] ?? "", to: work.for, isAlone: !work.for && isNobodyThere(agents?.agents, atWork?.agents ?? []) });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    }
    isSending.current = false;
  };

  return (
    <form
      id="hand"
      ref={own}
      role="dialog"
      aria-label="Hand work to the team"
      onSubmit={(event) => {
        event.preventDefault();
        void send();
      }}
      onKeyDown={(event) => {
        if (event.key !== "Escape" || event.nativeEvent.isComposing) return;
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }}
    >
      <textarea
        ref={box}
        rows={1}
        aria-label="What should the team do?"
        aria-invalid={why !== "" || undefined}
        placeholder="What should the team do?"
        maxLength={MOST}
        value={words}
        {...names.field}
        onChange={({ target }) => {
          names.onType(target);
          setWhy("");
        }}
        onKeyDown={(event) => {
          if (names.onKeyDown(event) || event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
          event.preventDefault();
          void send();
        }}
      />
      {names.shown}
      {why && <p role="alert">{why}</p>}
      <div>
        {keys.length > 0 && (
          <span className="along">
            <bdi>{keys.length === 1 ? (page?.title ?? along.get(keys[0]!)) : many(keys.length, "page")}</bdi>
            <button
              type="button"
              aria-label="Leave it out"
              title="Leave it out"
              onClick={() => {
                setAlong(new Map());
                setAbout("");
                box.current?.focus();
              }}
            >
              ×
            </button>
          </span>
        )}
        {about && (
          <span className="along">
            <bdi title={about}>“{about.replace(/\s+/g, " ").slice(0, 40).trim()}{about.length > 40 && "…"}”</bdi>
            <button
              type="button"
              aria-label="Leave these words out"
              title="Leave these words out"
              onClick={() => {
                setAbout("");
                box.current?.focus();
              }}
            >
              ×
            </button>
          </span>
        )}
        {keys.length === 1 && (
          <label>
            <input type="checkbox" checked={isOnlyHere} onChange={({ target }) => setOnlyHere(target.checked)} />
            Only this page and what is below it
          </label>
        )}
        <Button kind="main" isSubmit>
          Hand over
        </Button>
      </div>
    </form>
  );
}

/** Says that the work is with the team, once that is so, and takes it back if somebody wants that. */
export function useTakingBack(handed: Handed | undefined): void {
  const space = useSpace();
  const { go } = useGoing();
  const task = handed?.task;
  const { say, tell } = useTelling();
  const { value } = useAnswer<TaskStory>(task ? taskOf(task) : null);
  const newest = useRef(1);
  useEffect(() => {
    if (value) newest.current = value.line.version;
  }, [value]);
  const now = useRef({ say, tell, space, go });
  useEffect(() => void (now.current = { say, tell, space, go }));
  useEffect(() => {
    if (!handed) return;
    const { task, to, isAlone } = handed;
    newest.current = 1;
    const { say } = now.current;
    say({
      says: isAlone ? "Handed to the team. No agent runs now, so it begins when one starts" : `Handed to ${to ? nameOf(to) : "the team"}`,
      ...(isAlone && { more: { name: "Show the agents", does: () => now.current.go("/people") }, stays: 9_000 }),
      undo: () => {
        const { say, tell, space } = now.current;
        void space.act<MovedTask>("/v1/do/task.move", { task, saw: newest.current, to: "dropped" }, [taskOf(task), AT_WORK, TODAY]).then(
          () => say({ says: "Taken back" }),
          (error: unknown) => tell(whyOf(error)),
        );
      },
    });
  }, [handed]);
}
