import { createContext, useCallback, useContext, useEffect, useReducer, useSyncExternalStore, type MouseEvent } from "react";

import type { Commit } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import type { Said } from "../design/toast.tsx";

export type Place = {
  /** What stands before each address, such as `/s/tea`, or nothing with one space. */
  before: string;
  /** Without what stands before it. */
  path: string;
  query: URLSearchParams;
};

/** `beside` is another look at the same page: nothing moves, and the keyboard stays. `instead` does the same, and the way
 * back leads past it. */
export type How = "anew" | "beside" | "instead";

export type Going = {
  place: Place;
  /** What a link to this address of the space needs. */
  link: (to: string, how?: How) => { href: string; onOpen: (event: MouseEvent) => void };
  go: (to: string, how?: How) => void;
  /** From now on every address here names this space. */
  settle: (space: string) => void;
};

export type Telling = {
  /** What was just done. */
  say: (said: Said) => void;
  /** What did not work, or what a person has to know. It stays until they close it. */
  tell: (words: string) => void;
  /** Takes these words away, if they still stand there and are not true any more. */
  untell?: (words: string) => void;
};

/** The parts of the settings: first those of this person, and then those of the space. */
export type SettingsPart = "look" | "account" | "computers" | "space" | "members" | "agents" | "plugins" | "safety" | "vault" | "models" | "profiles";

/** What more than one part of the app opens. `app.tsx` says how, so that none of them has to know the others. */
export type Opening = {
  /** Begins a new page in this place: `""` is beside the first places, and without one it goes where the reader is.
   * `isAtOnce`, for the alt key, asks nothing. */
  newPage: (at?: string, how?: { isAtOnce?: boolean }) => void;
  /** Makes another page beside this one with the same words, and goes to it. */
  copy: (key: string) => void;
  /** The one window with all that can be set. `profile` opens one profile of Profiles. */
  settings: (at?: SettingsPart, profile?: string) => void;
  /** Brings in someone new, a person or an agent. */
  invite: () => void;
  /** Keeps another page at hand, in a tab of the app. */
  tab?: (to: string, name: string) => void;
  /** Shows a page beside the one that is read. */
  beside?: (key: string) => void;
};

export const OpeningContext = createContext<Opening | null>(null);
export const SpaceContext = createContext<Space | null>(null);
export const GoingContext = createContext<Going | null>(null);
export const TellingContext = createContext<Telling | null>(null);

function given<Value>(value: Value | null): Value {
  if (value === null) throw new Error("this part stands outside of the app");
  return value;
}
export const useSpace = (): Space => given(useContext(SpaceContext));
export const useGoing = (): Going => given(useContext(GoingContext));
export const useOpening = (): Opening => given(useContext(OpeningContext));
export const useTelling = (): Telling => given(useContext(TellingContext));

/** Draws anew when one of these gets another answer than it has now. */
export function useWatching(questions: readonly string[]): void {
  const { answers } = useSpace();
  const [, tell] = useReducer((turn: number) => turn + 1, 0);
  const all = questions.join("\n");
  const now = questions.map((question) => ({ answer: answers.read(question).answer }));
  // It begins with `now` of the same drawing in which the questions became others.
  useEffect(() => {
    const ends = all.split("\n").flatMap((question, at) => (question ? [answers.watch(question, tell, now[at])] : []));
    return () => ends.forEach((end) => end());
  }, [answers, all]);
}

/** The answer to a question, kept up to date while it is in sight. The last one stays until a newer one is here. Without a
 * question nothing is asked. `at` is where the space stood when it was asked. */
export function useAnswer<Value>(question: string | null): { value: Value | undefined; why: unknown; isFresh: boolean; at: Commit | undefined } {
  const { answers } = useSpace();
  useWatching(question === null ? [] : [question]);
  const told = question === null ? undefined : answers.read(question);
  // The server says what each question brings. A Rust test compares that with `client/shapes.ts`.
  return { value: told?.answer?.value as Value | undefined, why: told?.why, isFresh: told?.state === "fresh", at: told?.answer?.at };
}

/** What someone types and has not sent, by page and box. News, another page and a login that ended leave it alone. */
export function useWords(id: string, box: string): [string, (words: string) => void] {
  const { words } = useSpace();
  const typed = useSyncExternalStore(useCallback((tell: () => void) => words.watch(id, box, tell), [words, id, box]), () => words.at(id, box), () => words.at(id, box));
  return [typed, useCallback((now: string) => words.type(id, box, now), [words, id, box])];
}

export function useMedia(rule: string): boolean {
  return useSyncExternalStore(
    (tell) => {
      const list = matchMedia(rule);
      list.addEventListener("change", tell);
      return () => list.removeEventListener("change", tell);
    },
    () => matchMedia(rule).matches,
    () => false,
  );
}
/** There is no room for a list at the side. The styles have the same number. */
export const useIsNarrow = (): boolean => useMedia("(max-width: 800px)");
