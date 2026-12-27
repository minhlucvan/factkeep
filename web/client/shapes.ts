/** Names a page for as long as it lives. Its address can change, and this cannot. */
export type Id = string;

/** Counts the changes of a space. What was read at a later one is newer. */
export type Commit = number;

/** One version of a page, as an answer brought it. */
export type Version<Value> = { id: Id; version: number; at: Commit; value: Value };

/** What an answer brought, and where the space stood then. */
export type Answer<Value> = { at: Commit; value: Value };

// What the server answers today. A Rust test compares each with a real answer: `crates/cli/tests/server/shapes.rs`.

/** One value of a property: nothing, one, several, or something that is shown as it is. */
export type Held = string | string[] | { as_is: string } | null;

/** Who wrote: a person, or an agent and for whom. */
export type Author = { agent?: string; model?: string; session?: string; person?: string };

export type Change = {
  /** A space that is not carried over yet has none. */
  id?: Id;
  key: string;
  version: number;
  status: "proposed" | "supported" | "stale" | "disputed" | "superseded" | "wrong";
  commit: Commit;
  at: string;
  by: Author;
};

/** `POST /v1/team/changed` */
export type Changes = { changed: Change[]; unreadable?: unknown[]; upto: Commit; more: boolean };

/** `GET /api/activity`, of which only `upto` is in use. */
export type Head = { changed: unknown[]; since: Commit; total: number; upto: Commit };

/** `GET /v1/me` */
export type Me = {
  workspace: string;
  title: string;
  name: string;
  role: string;
  key: string;
  ends_at: string | null;
  parent: string | null;
  owner: string | null;
  instance: string | null;
  version: string;
  protocol: number;
};

/** `GET /api/page`. What is `unknown` is not in use yet: the page that uses it says what it is. */
export type Page = {
  key: string;
  version: number;
  newest: number;
  title: string;
  by: Author;
  at: string;
  trashed: boolean;
  /** Whether this person may change it. */
  writes: boolean;
  properties: { list: { name: string; held: Held; choice?: true }[]; beside: string[] };
  doc: unknown;
  links: unknown;
  from_file: unknown;
  history: unknown;
  only_words_of_folder: boolean;
  /** Only the newest version has these, and only if it is not in the trash. */
  standing?: unknown;
  waits?: unknown;
  may_approve?: unknown;
  fields?: unknown;
  values?: unknown;
  moved?: unknown;
  rests_on?: unknown;
  upto?: unknown;
};

/** `POST /api/page/field` */
export type FieldSet = { key: string; version: number; fields: Record<string, Held> };

/** Any refusal. `code` never changes, and `message` says what to do. */
export type Refused = { code: string; message: string };

/** The same, if someone else was faster with this value. */
export type FieldRefused = Refused & { now: Held };
