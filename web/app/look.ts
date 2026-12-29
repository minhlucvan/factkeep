import { chosen, choose } from "../client/kept.ts";

export type Colours = "system" | "light" | "dark";
export const coloursNow = (): Colours => chosen("look") ?? "system";

/** Light, dark, or as the computer has it. Only this browser knows it. */
export function setColours(now: Colours): void {
  choose("look", now === "system" ? undefined : now);
  showColours(now);
}

export function showColours(now: Colours = coloursNow()): void {
  if (now === "system") delete document.documentElement.dataset["theme"];
  else document.documentElement.dataset["theme"] = now;
}

/** The other one of light and dark than what is seen now. */
export const otherColours = (now: Colours, isSystemDark: boolean): Colours => ((now === "system" ? isSystemDark : now === "dark") ? "light" : "dark");
