import type { AgentSetup } from "../../client/shapes.ts";

/** What a person types on their Mac. The address is there because that Mac may know no space yet. */
export const commandOf = (agent: string, address: string): string => `factkeep runner setup ${agent} ${address}`;

export type SetupStage = "mac" | "answers" | "yes" | "works";
/** How far the setup is. What the computer told counts more than what was pressed here, so it holds after a reload too. */
export function stageOf(setup: Pick<AgentSetup, "runs" | "approved" | "version" | "uses">, isIn: boolean): SetupStage {
  if (setup.uses) return setup.runs && setup.approved !== null && setup.approved === setup.version ? "works" : "yes";
  return isIn ? "answers" : "mac";
}

/** The dearest token of the model costs this, in cents for a million, on that day. `runner/setup.rs` says the same in the
 * terminal. */
const CENTS = 120;
export const PRICES_OF = "29 December 2026";
export const tokensInWords = (tokens: number): string => (tokens >= 1e6 && tokens % 1e6 === 0 ? `${tokens / 1e6} million` : tokens.toLocaleString("en-GB"));
/** Rounded up, so that nobody pays more than it says. */
export function costOf(tokens: number): string {
  const cents = Math.ceil((tokens * CENTS) / 1e6);
  return `${cents % 100 ? (cents / 100).toFixed(2) : cents / 100} USD`;
}
