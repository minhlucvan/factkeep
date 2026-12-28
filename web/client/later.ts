/** Runs something after some milliseconds. A test gives its own. */
export type Later = (wait: number, run: () => void) => void;

export const later: Later = (wait, run) => void setTimeout(run, wait);

const WAITS = [1_000, 2_000, 4_000];

/** How long to wait after so many tries without luck. */
export const waitAfter = (tries: number): number => WAITS[tries - 1] ?? 15_000;
