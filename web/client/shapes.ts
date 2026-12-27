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

/** What the server tells of all spaces that this browser is signed in to. It names what changed, and never the words. */
export type NewsEvent =
  | { event: "hello"; spaces: { space: string; role: Role; upto: Commit }[] }
  | { event: "changed"; space: string; upto: Commit; pages: { id?: Id; key: string }[]; more: boolean }
  | { event: "access"; space: string; role: Role }
  | { event: "ended"; space: string }
  | { event: "again"; space: string; upto: Commit }
  | { event: "beat" };

/** `POST /v1/ask/news`. `GET /v1/news` tells the same events. */
export type NewsTold = { events: NewsEvent[]; mark: string };

/** `GET /api/activity`, of which only `upto` is in use. */
export type Head = { changed: unknown[]; since: Commit; total: number; upto: Commit };

/** `GET /v1/me` */
export type Me = {
  workspace: string;
  title: string;
  name: string;
  role: Role;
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

/** What a person may do in a space. */
export type Role = "read" | "work" | "approve" | "manage";

/** How an agent stands in the team. On trial, a person reads so many of its results. */
export type Stands = "team" | { trial: { results: number } } | "out";

/** `POST /v1/members`. Only an agent stands somehow. */
export type Members = { members: { name: string; role: Role; stands?: Stands }[] };

/** `POST /v1/members/role` */
export type RoleSet = { name: string; role: Role };

/** `POST /v1/team/agents`: every agent with a handbook, also one that has no login yet. */
export type Agents = {
  agents: {
    agent: string;
    /** The version of its handbook that counts, and a newer one that waits for a person. */
    approved?: number;
    waits?: number;
    seat: { place: "sees" | "writes"; window: boolean; tools: Record<string, string> };
    /** The first sentence of its handbook. */
    job?: string;
    stands: Stands;
    trial?: { results: number; good: number };
    heard_at?: string;
    quiet: boolean;
  }[];
};

/** `GET /api/agents`, of which only what each works on is in use. */
export type AtWork = {
  agents: {
    key: string;
    works: { task: string; title: string; instance: string; until: string; agent: unknown }[];
    works_total: number;
    title?: unknown;
    version?: unknown;
    standing?: unknown;
    approved?: unknown;
    recorded_at?: unknown;
    taken_back?: unknown;
    owner: unknown;
    by_hand: unknown;
  }[];
  more: boolean;
};

/** `POST /v1/team/beginning`: how far a new space is with a folder that a team brings in. */
export type Beginning = { is_new: boolean; folders?: { key: string; approved: boolean; pages: number }[] };

/** `POST /v1/start`: what a person pastes to start an agent. */
export type StartText = { agent: string; text: string };

/** `POST /api/join`: the computer that shows a code and waits. The name is its own word for itself. */
export type Computer = { computer: string | null; ends_at: string };

/** What a list says of a page. `id` stays when it moves. Without `opens` it is no text, and the pages of today show it. */
export type Listed = { id?: string; title: string; opens: boolean; icon?: string; table?: boolean; version: number; by: Author; at: string; checked?: unknown };

/** `GET /api/pages`: what stands directly in a place. A place without a page is a folder, and `written` is its name outside. */
export type Places = { places: { key: string; page: Listed | null; below: number; written: string | null }[]; total: number };

/** `GET /api/pages/find` */
export type Found = { found: (Listed & { key: string; line: string | null })[]; total: number };

/** `GET /api/favourites` */
export type Favourites = { favourites: { key: string; page: Listed | null; written: string | null }[] };

/** `GET /v1/spaces`: those that this browser is signed in to. */
export type Spaces = { spaces: { address: string; name: string; you: string; role: Role }[] };

/** `POST /v1/spaces`. Nobody can read the secret a second time. */
export type SpaceMade = { address: string; name: string; you: string; secret: string };

/** Any refusal. `code` never changes, and `message` says what to do. */
export type Refused = { code: string; message: string };

/** The same, if someone else was faster with this value. */
export type FieldRefused = Refused & { now: Held };
