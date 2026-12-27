import type { Id } from "./shapes.ts";

/** A page as an answer names it. An answer to an older question may lack the id. */
export type Which = { id?: Id | undefined; key: string };

/** Which page this is. The id stays when the page moves, and its address does not. So whoever compares two pages, or
 * remembers one, takes this and never the address. This is the only place that decides it. */
export const idOf = ({ id, key }: Which): Id => id ?? key;

/** The same for a question to the server. It refuses an id and an address that name two pages, so one of them is enough. */
export const naming = ({ id, key }: Which): { id: Id } | { key: string } => (id === undefined ? { key } : { id });
