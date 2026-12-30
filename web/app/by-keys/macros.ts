import type { Held } from "../../client/shapes.ts";
import { COMMANDS } from "../commands.ts";
import type { Change } from "../keys.ts";

/** One line of a macro: a command by its name, a change, or that the entry is opened. No press is in it, so it still works
 * when a key changes. */
export type Line = { does: string } | { opens: true } | Change;
export type Macro = { letter?: string; lines: readonly Line[] };

/** So many lines a macro has at the most. */
export const MOST = 50;
/** They only open something. What comes out of it is a line of its own, or nothing that one repeats. */
const NO_LINE = ["find", "side", "keys", "learn", "settings", "move", "again", "record", "play", "macros"];
/** They open a text, and what stands in it is for a person to write. */
const WORDS = ["comment", "edit", "rename", "property"];

const commandOf = (id: string) => COMMANDS.find((one) => one.id === id);
const isCareful = (line: Line): boolean => "does" in line && commandOf(line.does)?.careful === true;

/** The lines with what was done now. Whoever takes something back did not mean it. */
export function linesWith(lines: readonly Line[], line: Line): readonly Line[] {
  if (!("does" in line)) return [...lines, line];
  if (line.does === "undo") {
    const at = lines.findLastIndex((one) => "is" in one || isCareful(one));
    return at < 0 ? lines : lines.toSpliced(at, 1);
  }
  return NO_LINE.includes(line.does) ? lines : [...lines, line];
}

export function wordsOf(line: Line): string {
  if ("opens" in line) return "Open";
  if ("does" in line) return commandOf(line.does)?.name ?? line.does;
  return line.is === "move" ? `Move to ${line.name}` : `${line.called} is ${line.words || "empty"}`;
}

export type Doing = {
  /** Whether this place has the command, now or in a moment. */
  can: (id: string) => Promise<boolean>;
  run: (id: string) => Promise<void>;
  /** `false` if nothing is in front that it could change. */
  change: (change: Change) => Promise<boolean>;
  open: () => Promise<boolean>;
  /** Whether somebody ended it. */
  isEnded: () => boolean;
};
export type Stop = { at: Line; why: "yours" | "not here" | "words" | "ended" | "failed" | "many"; error?: unknown };

/** Does one line after the other, until one is for the person to do or does not work. */
export async function played(lines: readonly Line[], { can, run, change, open, isEnded }: Doing): Promise<{ done: number; stopped?: Stop }> {
  for (const [done, at] of lines.entries()) {
    const stop = (why: Stop["why"], error?: unknown) => ({ done, stopped: { at, why, ...(error !== undefined && { error }) } });
    if (isEnded()) return stop("ended");
    if (done === MOST) return stop("many");
    if (isCareful(at)) return stop("yours");
    try {
      if ("does" in at) {
        if (!(await can(at.does))) return stop("not here");
        await run(at.does);
        if (WORDS.includes(at.does) && done < lines.length - 1) return { ...stop("words"), done: done + 1 };
      } else if (!(await ("opens" in at ? open() : change(at)))) return stop("not here");
    } catch (error) {
      return stop("failed", error);
    }
  }
  return { done: lines.length };
}

/** What a person hears when it stopped. */
export function stopSays({ at, why }: Stop, done: number, all: number): string {
  const so = done ? ` ${done} of ${all} steps ${done === 1 ? "is" : "are"} done.` : " Nothing was changed.";
  if (why === "yours") return `Stopped before “${wordsOf(at)}”. That is yours to do.${so}`;
  if (why === "not here") return `Stopped, because “${wordsOf(at)}” does not work here.${so}`;
  if (why === "words") return `Stopped, so that you can write.${so}`;
  if (why === "many") return `Stopped after ${MOST} steps.`;
  return `Stopped at “${wordsOf(at)}”.${so}`;
}

/** Why a macro cannot have this letter. */
export function letterWrong(letter: string, all: readonly Macro[], at: number): string | undefined {
  const own = letter.toLowerCase();
  if (!own) return undefined;
  if (!/^\p{L}$/u.test(own)) return "Take one letter.";
  if (own === "r" || own === "q") return "R records and Q plays the last one. Take another letter.";
  if (all.some((one, place) => place !== at && one.letter === own)) return `${own.toUpperCase()} has a macro already. Take another letter.`;
  return undefined;
}

/** With a new one, which is the last one from then on. Only one stays without a letter. */
export const put = (all: readonly Macro[], macro: Macro): readonly Macro[] => [...all.filter((one) => one !== macro && one.letter !== macro.letter), macro];

const isHeld = (held: unknown): held is Held => held === null || typeof held === "string" || (Array.isArray(held) && held.every((one) => typeof one === "string"));
function isLine(line: unknown): line is Line {
  if (typeof line !== "object" || line === null) return false;
  const one = line as Record<string, unknown>;
  const has = (...names: string[]) => names.every((name) => typeof one[name] === "string");
  if (one["is"] === "set") return has("name", "called", "words") && isHeld(one["held"]);
  if (one["is"] === "move") return has("to", "name");
  return one["opens"] === true || (typeof one["does"] === "string" && commandOf(one["does"]) !== undefined);
}

/** The macros in what the browser kept. Whatever is none is left out. */
export function macrosIn(kept: unknown): readonly Macro[] {
  if (!Array.isArray(kept)) return [];
  const isMacro = (one: unknown): one is Macro => {
    const { letter, lines } = (one ?? {}) as Record<string, unknown>;
    return Array.isArray(lines) && lines.length > 0 && lines.every(isLine) && (letter === undefined || (typeof letter === "string" && letter !== "" && letterWrong(letter, [], 0) === undefined));
  };
  return kept.filter(isMacro);
}
