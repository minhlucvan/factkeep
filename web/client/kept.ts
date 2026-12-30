/** The only place that keeps something in the browser: choices of the look and the keys, and what signing in needs. Never a page or
 * an answer. The one thing with words that someone typed are the macros of a person: they go when the login ends. */

/** The choices, and what each may be. Anything else there is as if nothing was chosen. */
const CHOICES = { look: ["light", "dark"], letters: ["off"], keys: ["shown"] } as const;

export type Choice = keyof typeof CHOICES;
export type Chosen<Name extends Choice> = (typeof CHOICES)[Name][number];

const under = (name: Choice): string => `factkeep-${name}`;

/** Some browsers refuse to keep anything. Then each choice holds until the page closes. */
function quietly<Value>(work: () => Value): Value | undefined {
  try {
    return work();
  } catch {
    return undefined;
  }
}

export function chosen<Name extends Choice>(name: Name): Chosen<Name> | undefined {
  const kept = quietly(() => localStorage.getItem(under(name)));
  return CHOICES[name].find((one) => one === kept);
}

export function choose<Name extends Choice>(name: Name, value: Chosen<Name> | undefined): void {
  quietly(() => (value === undefined ? localStorage.removeItem(under(name)) : localStorage.setItem(under(name), value)));
}

/** Whether someone wanted no more of the first steps of a space. `space` is what stands before its addresses. The pages of
 * today keep it under the same name. */
export const areStepsHidden = (space: string): boolean => quietly(() => localStorage.getItem(`steps hidden ${space}`) !== null) ?? false;
export const hideSteps = (space: string): void => quietly(() => localStorage.setItem(`steps hidden ${space}`, "1"));

/** Whether this person was told once that a command has a key. */
export const isTold = (command: string): boolean => quietly(() => localStorage.getItem(`factkeep-told ${command}`) !== null) ?? true;
export const setTold = (command: string): void => quietly(() => localStorage.setItem(`factkeep-told ${command}`, "1"));

/** The macros of one person in one space. */
const macrosOf = (who: string): string => `factkeep-macros ${who}`;
export const keptMacros = (who: string): unknown => quietly(() => JSON.parse(localStorage.getItem(macrosOf(who)) ?? "[]") as unknown);
export const keepMacros = (who: string, all: readonly unknown[]): void => quietly(() => (all.length ? localStorage.setItem(macrosOf(who), JSON.stringify(all)) : localStorage.removeItem(macrosOf(who))));

/** Forgets the macros of everybody, or only those that `isGone` says yes to. */
export const forgetMacros = (isGone: (who: string) => boolean = () => true): void =>
  quietly(() => {
    const all = Array.from({ length: localStorage.length }, (_, at) => localStorage.key(at) ?? "");
    const begin = macrosOf("");
    for (const name of all) if (name.startsWith(begin) && isGone(name.slice(begin.length))) localStorage.removeItem(name);
  });

/** What `factkeep review` gave this browser to sign in. The pages of today wrote it. */
export const secret = (): string | undefined => quietly(() => localStorage.getItem("factkeep-secret")) ?? undefined;
