import { COMMANDS } from "./commands.ts";

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);
const CAPS: Readonly<Record<string, string>> = { " ": "Space", ArrowDown: "↓", ArrowUp: "↑", ArrowLeft: "←", ArrowRight: "→", Escape: "Esc", Enter: "Enter" };
const cap = (key: string): string => CAPS[key] ?? key.toUpperCase();

/** What stands on the keys of `g t` or `mod+k`, one after the other. */
export const capsOf = (keys: string): string[] => (keys === " " ? ["Space"] : keys.split(" ").map((key) => (key.startsWith("shift+") ? `⇧${cap(key.slice(6))}` : key.startsWith("mod+") ? `${isMac ? "⌘" : "Ctrl "}${cap(key.slice(4))}` : cap(key))));
export const SEND = isMac ? "⌘ Enter" : "Ctrl Enter";

/** What a control says to a program that reads the page: which command it is, and its key. A chain is no key for that, and
 * stands only in the list. */
export function says(id: string): { "data-command": string; "aria-keyshortcuts"?: string } {
  const own = COMMANDS.find((one) => one.id === id)?.keys?.filter((key) => key === " " || !key.includes(" ")) ?? [];
  const all = own.flatMap((key) => (key.startsWith("mod+") ? ["Meta+", "Control+"].map((mod) => mod + cap(key.slice(4))) : [key === " " ? "Space" : key.startsWith("shift+") ? `Shift+${key.slice(6)}` : key.length > 1 ? key : key.toUpperCase()]));
  return { "data-command": id, ...(all.length && { "aria-keyshortcuts": all.join(" ") }) };
}
