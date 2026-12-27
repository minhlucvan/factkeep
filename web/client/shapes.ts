/** Names a page for as long as it lives. Its address can change, and this cannot. */
export type Id = string;

/** Counts the changes of a space. What was read at a later one is newer. */
export type Commit = number;

/** One version of a page, as an answer brought it. */
export type Version<Value> = { id: Id; version: number; at: Commit; value: Value };

/** What an answer brought, and where the space stood then. */
export type Answer<Value> = { at: Commit; value: Value };
