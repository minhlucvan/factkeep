/** What a lesson teaches, one after the other. Each step is over when its command ran, and by nothing else. */
export const COURSE = [
  { id: "down", says: "Go down one line" },
  { id: "look", says: "Look inside. Hold it for a short look" },
  { id: "yes", says: "It looks right, so say yes" },
  { id: "undo", says: "Changed your mind? Take it back" },
  { id: "find", says: "Find a page or do something by its name. Esc closes it" },
  { id: "today", says: "Press G and wait: it shows where you can go. T leads to your own Today" },
] as const;

/** At which step somebody is after a command ran. */
export const after = (at: number, id: string): number => (COURSE[at]?.id === id ? at + 1 : at);
