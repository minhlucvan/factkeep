import { useEffect, useRef, useState, type ReactNode } from "react";

import { keepMacros, keptMacros } from "../../client/kept.ts";
import { hears, isWriting, keys, type Change } from "../keys.ts";
import { folderAddress } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { many, whyOf } from "../words.ts";
import { changeAll, type Outcome, type Pages } from "./again.ts";
import { entries } from "./areas.ts";
import { linesWith, macrosIn, played, put, stopSays, type Line, type Macro } from "./macros.ts";
import { Macros, Running } from "./macros.tsx";

/** So long a page may take before a line of a macro does not work there. */
const COMES = 2_000;
/** So long each line of a macro stands, so that one sees what it does. */
const STANDS = 140;

const wait = (time: number) => new Promise((done) => setTimeout(done, time));
async function until(is: () => boolean): Promise<boolean> {
  const end = performance.now() + COMES;
  while (!is() && performance.now() < end) await wait(30);
  return is();
}

type Own = {
  /** What is in front, or was selected. */
  chosen: () => Pages;
  /** The entry with the keyboard. */
  entry: () => HTMLElement | undefined;
  /** The page that is read now. */
  here: string | undefined;
};

/** Doing the last change again, and what a person recorded. */
export function useAgain({ chosen, entry, here }: Own) {
  const space = useSpace();
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const works = space.me.role !== "read";
  const who = `${space.me.workspace} ${space.me.name}`;
  const [last, setLast] = useState<Change>();
  const [all, setAll] = useState<readonly Macro[]>(() => macrosIn(keptMacros(who)));
  const [lines, setLines] = useState<readonly Line[]>();
  const [plays, setPlays] = useState<{ line: Line | undefined; at: number; of: number }>();
  const [isOpen, setOpen] = useState(false);
  const isEnded = useRef(false);
  // A macro goes on while pages come and go.
  const now = useRef({ chosen, entry, here });
  useEffect(() => void (now.current = { chosen, entry, here }));

  const isRecording = lines !== undefined;
  const isPlaying = plays !== undefined;
  useEffect(
    () =>
      hears((what) => {
        if (what.is === "changed") {
          const { change, done } = what;
          setLast(change);
          setLines((all) => all && linesWith(all, change));
          // What did not work is no line.
          done.catch(() => {
            setLast((now) => (now === change ? undefined : now));
            setLines((all) => all?.filter((one) => one !== change));
          });
        } else if (what.is === "done") {
          const isEndOfWords = what.id === "back" && keys.target instanceof HTMLElement && isWriting(keys.target);
          if (!isEndOfWords) setLines((all) => all && linesWith(all, { does: what.id }));
        }
      }),
    [],
  );

  // The browser itself presses what has the keyboard.
  useEffect(() => {
    if (!isRecording) return;
    const pressed = ({ target }: MouseEvent) => {
      if (target instanceof Node && now.current.entry()?.contains(target)) setLines((all) => all && linesWith(all, { opens: true }));
    };
    document.addEventListener("click", pressed, true);
    return () => document.removeEventListener("click", pressed, true);
  }, [isRecording]);

  const keep = (all: readonly Macro[]) => {
    setAll(all);
    keepMacros(who, all);
  };
  const follow = (from: string, to: string) => {
    const { here } = now.current;
    if (here === from || here?.startsWith(`${from}/`)) go(folderAddress(to + here.slice(from.length)), "instead");
  };
  const change = (what: Change, pages: Pages) => changeAll({ space, follow }, what, pages);
  const undoing = (all: readonly Outcome[]) => () =>
    void (async () => {
      try {
        for (const { undo } of [...all].reverse()) await undo?.();
      } catch (error) {
        tell(whyOf(error));
      }
    })();

  /** Does a change on what is in front, says it, and is a line of what is recorded. */
  const changeHere = async (what: Change, pages: Pages, onDone?: () => void) => {
    const outcome = change(what, pages);
    void keys.changed(what, outcome.then(({ why }) => (why === undefined ? undefined : Promise.reject(why)))).catch(() => undefined);
    const { count, says, undo, why } = await outcome;
    if (why !== undefined) tell(whyOf(why));
    else onDone?.();
    if (count || why === undefined) say({ says, ...(undo && { undo: undoing([{ count, says, undo }]) }) });
  };

  const record = () => {
    if (!lines) return setLines([]);
    setLines(undefined);
    if (!lines.length) return say({ says: "Nothing was recorded" });
    keep(put(all, { lines }));
    say({ says: `${many(lines.length, "step")} recorded`, keys: ["Q", "Q"], more: { name: "Give it a letter", does: () => setOpen(true) }, stays: 6_000 });
  };

  const play = async (key?: string) => {
    if (isRecording) return say({ says: "End the recording first", keys: ["Q", "R"], stays: 2_600 });
    const letter = key?.split(" ")[1];
    const macro = letter && letter !== "q" ? all.find((one) => one.letter === letter) : all.at(-1);
    if (!macro) return say({ says: `No macro has the letter ${letter?.toUpperCase()}`, stays: 2_600 });
    if (macro !== all.at(-1)) keep(put(all, macro));
    const { lines } = macro;
    const outcomes: Outcome[] = [];
    let at = 0;
    const next = async (line: Line) => {
      setPlays({ line, at: ++at, of: lines.length });
      await wait(STANDS);
    };
    isEnded.current = false;
    const find = () => now.current.entry();
    const { done, stopped } = await played(lines, {
      isEnded: () => isEnded.current,
      can: (id) => until(() => keys.now().some((one) => one.id === id)),
      run: async (id) => {
        await next({ does: id });
        const before = location.href;
        keys.run(id, "click");
        await wait(30);
        // The next line may be about what the new page has.
        if (location.href !== before) await until(() => (id === "back" ? find() !== undefined : entries().length > 0 || document.querySelector("#scroll h1") !== null));
      },
      change: async (what) => {
        await until(() => now.current.chosen().size > 0);
        const pages = now.current.chosen();
        if (!pages.size) return false;
        await next(what);
        const outcome = await change(what, pages);
        if (outcome.count) outcomes.push(outcome);
        if (outcome.why !== undefined) throw outcome.why;
        return true;
      },
      open: async () => {
        await until(() => find() !== undefined);
        const one = find();
        if (!one) return false;
        await next({ opens: true });
        const before = location.href;
        one.click();
        await until(() => location.href !== before && (now.current.here !== undefined || document.querySelector("#scroll h1") !== null));
        return true;
      },
    });
    setPlays(undefined);
    const undo = outcomes.length > 0 && { undo: undoing(outcomes) };
    if (stopped?.error !== undefined) tell(whyOf(stopped.error));
    if (stopped) say({ says: stopSays(stopped, done, lines.length), ...undo, stays: 6_000 });
    else say({ says: `${many(done, "step")} played`, keys: ["Q", (macro.letter ?? "q").toUpperCase()], ...undo });
  };

  const parts: ReactNode = (
    <>
      {isRecording && <Running does="Recording" line={lines.at(-1)} onEnd={record} />}
      {plays && <Running does={`${plays.at} of ${plays.of}`} line={plays.line} onEnd={() => (isEnded.current = true)} />}
      {isOpen && <Macros all={all} onKeep={keep} onClose={() => setOpen(false)} />}
    </>
  );
  return {
    parts,
    change: changeHere,
    letters: all.flatMap(({ letter }) => letter ?? []),
    /** Whether a press on Escape ended a macro. */
    stops: () => isPlaying && (isEnded.current = true),
    commands: works &&
      !isPlaying && {
        record,
        macros: () => setOpen(true),
        ...(all.length > 0 && { play: (_: unknown, key?: string) => void play(key) }),
        ...(last && { again: () => (chosen().size ? void changeHere(last, chosen()) : false) }),
      },
  };
}
