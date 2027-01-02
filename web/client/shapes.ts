import type { WorkPage } from "./handed.ts";
import type { PageJob } from "./jobs.ts";
import type { ShownColumn, ShownRow } from "./views.ts";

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

/** The last change of one thing, whatever it is. */
export type ChangedThing = {
  id?: string;
  key: string;
  version: number;
  commit: Commit;
  status: string;
  at: string;
  by: { agent?: string; person?: string; session?: string };
  is: "task" | "review" | "artifact" | "fact";
  title?: string | null;
  /** How a task stands. */
  state?: "open" | "claimed" | "waiting" | "done" | "dropped";
  act?: "approve" | "refuse" | "comment";
  /** What a decision is about. */
  of?: { key: string; version: number } | null;
  words?: string | null;
};

/** `GET /api/activity` */
export type Head = { changed: ChangedThing[]; since: Commit; total: number; upto: Commit };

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
  /** The most bytes that one file may have. A server of before does not say it. */
  largest_file?: number;
};

/** One part of a text, as the editor holds it, a document of ProseMirror. */
export type Doc = { type: string; attrs?: Record<string, unknown>; text?: string; marks?: { type: string; attrs?: Record<string, unknown> }[]; content?: Doc[] };
/** Where a link in a text leads: to one page, or to none, or to one of several with the same name. */
export type LeadsTo = { to: string; title: string; opens: boolean; heading: string | null } | { to: null; many: number; name?: string; one_of?: { key: string; title: string; opens: boolean }[] };

/** Words of a page that come from another one, which has a newer version. Without `now`, nobody can tell. */
export type NewValue = { cite: number; key: string; title: string | null; name: string | null; was: string; now: string | null; by: Author | null; at: string | null; folder?: string };
/** Something that moved below a page, for whoever has to say that the page is still right. `used` is the version that the
 * page rests on. A page has its title, and its two versions are compared. A plain value stands here, then and now. */
export type Below = { key: string; used: number; version: number | null; title?: string; was?: unknown; now?: unknown; by: Author | null; at: string | null };
/** A property that someone else changed since this person said that they saw it. */
export type ChangedField = { name: string; was: Held; now: Held; by: Author; at: string; folder?: string };
/** The yes that counts for a page, and what is not as it was then. `look` says that a person should look again, `own` that
 * only whoever asks changed it, and `agents_get` which version agents work by. */
export type ApprovedPage = { version: number; by: string | null; at: string; words: boolean; fields: { name: string; was: Held; now: Held }[]; look: boolean; own: boolean; agents_get: number };
export type Standing = "waiting" | "approved" | "let_on" | "accepted" | "refused";
/** What a mandate said about a version that no person decided on: it accepted it, or it left it to a person, and why. No
 * agent and no person approved it. */
export type Ruled = {
  mandate: { key: string; version: number };
  given_by: string;
  accepted: boolean;
  stopped?: { why: string };
  checks?: { check: string; says: string; why: string }[];
  also?: { mandate: { key: string; version: number }; stopped: { why: string } }[];
};

/** Whether a page was the same as its file when a round of its folder ended. `silent`: that is more than an hour ago.
 * `kept_back`: the file has the approved text, and this page a newer one without a yes. `not_approved`: a person typed a
 * text into the file, and nobody approved it. */
export type PageRound = { at: string; is: "same" | "kept_back" | "not_approved" | "apart" | "changed"; silent?: true };
/** Who locked a page, and when. The server refuses nothing for it. */
export type LockedPage = { key: string; by: Author; at: string };
/** The change of one setting of a page, as `what` of `/v1/do/collection.change` with the page as `in`. Only for a person. */
export type FrameChange = { page: { font: "serif" | "mono" | null } | { wide: boolean } | { small: boolean } | { locked: boolean } };

/** How a page is shown to everybody. What is missing is as in the rest of the app. A locked page is no right: only the app
 * keeps people from writing in it by accident. */
export type Frame = { font?: "serif" | "mono"; wide?: true; small?: true; locked?: true };
export type Page = {
  key: string;
  version: number;
  newest: number;
  title: string;
  by: Author;
  at: string;
  trashed: boolean;
  /** What someone wants for the page. It waits for a person, and has not happened. */
  asks?: Asks;
  /** Whether this person may change it. */
  writes: boolean;
  /** What somebody chose for this page. None of it is a property. */
  look: Face;
  /** How it is shown to everybody. It is that of now, also for an old version. */
  frame: Frame;
  locked?: LockedPage;
  properties: { list: OneProperty[]; beside: string[] };
  /** The job that this page belongs to, if it is the plan or the page of one. */
  job?: PageJob | null;
  /** The task whose own page this is. */
  work?: WorkPage | null;
  /** Its kind, if it has one. `kind_unknown`: nobody can say it at this moment. */
  kind?: OfKind;
  kind_unknown?: boolean;
  /** The view that stands on top of the pages of its kind. */
  view_on_top?: string;
  led_here?: LedHere[];
  /** Left out if it cannot be read as one. */
  doc?: Doc;
  links: Record<string, LeadsTo>;
  /** Nobody can say yet where they lead. Then `links` is empty. */
  links_unknown?: true;
  /** The file of a folder outside that it is. */
  from_file: { folder: string; path: string } | null;
  /** What the last round of its folder said about the newest version. Left out if nobody told of one. */
  round?: PageRound;
  history: { version: number; from: number; by: Author; at: string; folder?: string }[];
  only_words_of_folder: boolean;
  /** Only the newest version has these, and only if it is not in the trash. */
  standing?: Standing;
  /** Whether it needs the yes of a person. */
  waits?: boolean;
  may_approve?: boolean;
  /** It was a kind with approved rules, and stands where no kind can be. So they do nothing. */
  rules_rest?: true;
  approved?: ApprovedPage;
  /** The mandate that accepted the newest version, if no person decided on it. */
  accepted?: Ruled;
  fields?: ChangedField[];
  values?: NewValue[];
  moved?: { key: string; version: number | null }[];
  below?: Below[];
  /** How much more of it moved that whoever asks may not read. */
  closed?: number;
  rests_on?: string[];
  /** Up to where this person has seen the page. */
  upto?: Commit;
};

/** One property of a page. `missing` says that its kind has it and the page does not, and `fits` what fits, if the value does not. `by` and `at` say who wrote its value, and `waits` is the newest value that waits for a yes. `worked` is what is worked out for whoever reads: what the page itself says of such a property does not count. */
export type OneProperty = { name: string; called?: string; held: Held; choice?: true; has?: KindProperty; fits?: string; missing?: true; by?: Author; at?: string; waits?: ValueWaits; worked?: WorkedValue };
/** A worked-out value, or `why` there is none. `left_out` says on how many pages a property has nothing or cannot be read. */
export type WorkedValue = { value?: string; unit?: string; why?: string; left_out?: { name: string; empty?: number; unread?: number }[]; rounded?: true };
/** From what a value comes. Without it somebody wrote it on the page. */
export type ValueFrom = { task: { key: string; title: string } } | { page: { key: string; title: string } } | { said: string } | "folder";
/** A value as it stood from one version on. */
export type ValueThen = { held: Held; by: Author; at: string; version: number; from?: ValueFrom };
/** A value that waits for a yes. `what` is the draft or the suggestion, for `/v1/do/value.take`. */
export type ValueWaits = ValueThen & { what: string };
/** `GET /v1/page/value`: `before` has the newest first, and `more` says that there is more of it. */
export type ValueStory = { name: string; called: string; now: ValueThen; before: ValueThen[]; more?: true; used_in?: { key: string; title: string }[]; waits?: ValueWaits[] };

/** A comment on a page. `then` is what stood at its place, and `lost` says that it does not stand there any more. */
export type Comment = {
  key: string;
  by: string | null;
  /** Whether a person wrote it. Nobody confirmed the others. */
  yours: boolean;
  words: string;
  version: number;
  recorded_at: string;
  open: boolean;
  at?: PlaceIn | null;
  lost?: boolean;
  then?: string | null;
};
/** A place in a text: exact words with a little of what stands around them, a cell of a table, or a part of a drawn page. */
export type PlaceIn = { passage: { quote: string; before?: string; after?: string } } | { cell: { row: string; column: string; heading?: string } } | { element: string };

/** `GET /api/artifact`: what a yes to one version of a page is about. `shown` names exactly this, and a yes gives it back. */
/** `show` is `frame` for a page and `image` for a picture. Nothing else can be shown. */
/** With `only_bytes`, nothing else of it differs from the older version. */
export type FileInfo = { name: string; media: string; size: number; show?: string | null; only_bytes?: boolean };
/** Where a canvas element stands. The camera of the view is not stored. */
export type CanvasAtShown = { x: number; y: number; width: number; height: number };
/** One point of a freehand line. */
export type CanvasPointShown = { x: number; y: number };
/** The shapes a shape element can be. */
export type CanvasShapeShown = "rectangle" | "ellipse" | "diamond";
/** What an element of a canvas is. It arrives tagged by its kind, as the Rust type says. */
export type CanvasKindShown =
  | { text: { text: string } }
  | { sticky: { text: string } }
  | { shape: { shape: CanvasShapeShown; text?: string } }
  | { connector: { from: string; to: string; text?: string } }
  | { ink: { points: CanvasPointShown[] } }
  | { frame: { title: string } }
  | { card: { key: string; version?: number } };
/** One thing on a canvas. Its id stays with it in every version. */
export type CanvasElementShown = { id: string; frame?: string; at: CanvasAtShown; kind: CanvasKindShown };
/** `Body::Canvas` format 1, as the server shows it. */
export type CanvasShown = { format: number; elements: CanvasElementShown[]; properties?: string };
export type Reviewed = Comparison & {
  /** What this app does not use. */
  by: string;
  mark: string;
  recorded_at: string;
  due: string | null;
  utc_offset: number;
  versions: unknown;
  cites?: unknown;
  key: string;
  kind: string;
  version: number;
  latest: number;
  title: string | null;
  title_cut: boolean;
  shown: string;
  standing: Standing;
  /** The version that counts as long as this one waits. */
  before: number | null;
  decision: { act: "approve" | "let_on" | "refuse" | null; version: number | null; by: string | null; recorded_at: string; words: string } | null;
  ruling?: Ruled;
  /** Something under it cannot be read, so nobody can say how it stands. */
  unchecked: boolean;
  gone: boolean;
  unreadable?: string;
  ignored: number;
  /** What it rests on and changed, and what of that is wrong or in dispute. */
  moved: string[];
  weak: string[];
  problems?: string[];
  cites_hidden?: number;
  /** The files that nobody can look into for keys and passwords, not even in parts. An empty name is the page itself. */
  unseen?: string[];
  cannot_read: { key: string; problem: string }[];
  cannot_read_total: number;
  made?: { how: "formula" | "query" | "script" | "step"; words?: string; at?: string; commit?: number; file?: string; by?: { key: string; version: number; newer: boolean } };
  comments: Comment[];
  comments_hidden: number;
  text?: string;
  /** Whether it is a page that a closed frame can show. */
  frame?: boolean;
  /** The file, if it is one. */
  file?: FileInfo;
  /** The canvas, if it is one. */
  canvas?: CanvasShown;
  /** Of a fact: its value in one line, and whether that is all of it. */
  value?: string;
  value_cut?: boolean;
  terms: { kind: string; status: string; valid: { from?: string; until?: string } | null; public_at: string | null; due: string | null };
  evidence: { source: string; quote?: string }[];
  sources: Record<string, { key: string; version: number; value?: string | null; missing?: boolean; problem?: string | null }>;
  sources_total: number;
};

/** `POST /api/page/save`: the page as it is now, and whether that made a version, also with changes of someone else. */
export type PageSaved = Pick<Page, "key" | "version" | "newest" | "title" | "by" | "at" | "writes" | "doc" | "links" | "links_unknown" | "properties" | "from_file" | "frame" | "locked" | "look"> & { written: boolean; joined: boolean; /** Values that do not fit the kind of the page. The page has what stood there before. */ not_taken?: { name: string; fits: string }[] };

/** `GET /v1/page/file/edit`: one file with words in a page that is a folder, as the editor holds it. `version` is that of the folder. */
export type FileOpened = Pick<Page, "key" | "version" | "newest" | "writes" | "links" | "links_unknown"> & { path: string; doc: Doc };

/** `POST /v1/do/page.file.save` */
export type FileSaved = FileOpened & { commit: Commit; written: boolean; joined: boolean };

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
    seat: { place: "sees" | "writes"; window: boolean; runs?: string; tools: Record<string, string> };
    /** The first sentence of its handbook. */
    job?: string;
    /** What a person chose for it. Without it the app has a rule. */
    look?: Face;
    /** The program in whose window it works, as a person said it. */
    program?: string;
    /** The profile that it uses. The server fills this from its assignment, or from Default. */
    profile?: string;
    /** What that profile is called, in words. */
    profile_name?: string;
    stands: Stands;
    /** The version of the newest decision about that. `member.place` takes it as `undo`. */
    decided?: number;
    /** `decide` says that enough of its results were read. */
    trial?: { results: number; good: number; sent_back?: number; decide?: boolean };
    heard_at?: string;
    quiet: boolean;
  }[];
};

/** `GET /api/agents`: which versions each has, what it works on, and who looks after it. */
export type AtWork = {
  agents: {
    key: string;
    works: { task: string; title: string; instance: string; until: string; agent: { key: string; version: number } | null }[];
    works_total: number;
    title?: string | null;
    /** Nothing, if it has a key and no page of its own. */
    version?: number;
    standing?: string | null;
    approved?: number | null;
    recorded_at?: unknown;
    /** A person took every yes back. */
    taken_back?: boolean;
    /** The person who logged it in. */
    owner: string | null;
    by_hand: boolean;
  }[];
  more: boolean;
};

/** `GET /v1/agent/setup`: how far the setup of an agent is. `uses` comes from its computer, once that is ready. */
export type AgentSetup = { agent: string; version: number | null; approved: number | null; runs: boolean; handbook: string | null; beside: string[]; computer: string | null; uses: Uses | null; profile?: string; profile_name?: string };
/** A running copy of an agent, and what it holds. Whether it still runs, nobody knows. */
export type AgentCopy = { instance: string; heard_at: string | null; owner?: string; computer?: string; nameless: boolean; holds: { instance: string; task: string; title: string; given?: string[]; until: string }[]; may_replace: boolean };
/** `GET /v1/agent/copies`. */
export type AgentCopies = { copies: AgentCopy[] };
/** `POST /v1/do/agent.back`: what a person pastes into the window that takes the place of a copy. */
export type WayBack = { commit: Commit; word: string; text: string; until: string; copy: AgentCopy };
/** `GET /v1/offers`: the agents and the plugins that come with the program. */
export type Offered = { offers: { name: string; about: string; handbook: string; writes: boolean }[]; plugins: { key: string; title: string; about: string; files: string[] }[] };
/** `GET /v1/tool-answer`: how far a question to a plugin is, and its answer in Markdown. */
export type ToolAnswer = { task: string; tool: string; stage: Stage; why?: string; answer?: { key: string; version: number; report: string } };

/** `POST /v1/team/beginning`: how far a new space is with a folder that a team brings in. */
export type Beginning = { is_new: boolean; folders?: { key: string; approved: boolean; pages: number }[] };

/** `POST /v1/start`: what a person pastes to start an agent. */
export type StartText = { agent: string; text: string };

/** How a part of a text looks, from one place in it to another. A link has its address too. */
export type Mark = [from: number, to: number, look: "strong" | "em" | "code" | "s"] | [from: number, to: number, look: "link", address: string];

/** One block of a text. `text` holds its words. */
export type Block = { n?: number | null; text: string; marks: Mark[] } & (
  | { shape: "heading"; level: number }
  | { shape: "paragraph" | "quote" | "rule" }
  | { shape: "item"; depth: number; marker: string }
  | { shape: "code"; problem?: string | null }
  | { shape: "table"; heading: string | null; columns: string[]; rows: string[][] }
  | { shape: "chart"; label: string; value: string; table: number; points: [string, number][]; line: boolean }
) &
  Partial<Changes>;

/** A part of a text, from one place in it to another. */
export type Part = [from: number, to: number];
/** What became of a block since an older version, as the server compared the two. One that is the same says nothing. */
export type Changes = {
  change: "new" | "gone" | "changed";
  /** Of a text: what is new in it, and how it was with what is gone from it. */
  ins: Part[];
  was: { text: string; marks: Mark[]; del: Part[] };
  /** Of a table: each cell that changed by its row and column, with what stood there. */
  cells: [row: number, column: number, was: string][];
  new_rows: number[];
  gone_rows: string[][];
  new_columns: number[];
  gone_columns: string[];
  reordered: string | null;
  /** Of a chart. */
  other_table: boolean;
  drawn_before: string | null;
};
/** What a comparison of two versions says, in the answer about a page and in that about a file of one. */
export type Comparison = {
  blocks?: Block[] | null;
  /** Why not everything that changed has a mark. */
  not_compared?: string | null;
  /** What the source says and the blocks do not. */
  left_out?: string[] | null;
  /** The properties of a page that changed, by the name that the page shows. Without it the server has them in the text. */
  properties?: { name: string; called: string; type?: string; unit?: string; was: Held; now: Held }[];
  /** What the pages are called that these lead to, by key. */
  titles?: Record<string, string>;
  /** What changed besides the text. */
  also?: { name: string; was: string; now: string }[] | null;
  /** The first lines that changed in the source of a page that is drawn in a frame. */
  source?: { lines: Block[]; total: number } | null;
  too_large?: boolean | number | null;
  /** Of a file: what became of all of it. */
  change?: Changes["change"] | null;
  /** The older version. Without one, nothing was compared. */
  since?: number | null;
};

/** `GET /v1/page/file`: one file of a page that is a folder. `left_out` is what the source says and the blocks do not. */
export type TextFile = { path: string; show: string; size?: number; too_large?: boolean; left_out?: string[]; blocks?: Block[] } & Pick<Comparison, "change" | "source" | "not_compared">;

export type LookedChange = "new" | "changed" | "follows" | "gone";
/** A cell that holds something. Without `shows` nobody calculated its formula yet, or it is gone. */
export type LookedCell = { at: string; row: number; column: number; shows?: string; is_value?: boolean; formula?: string; change?: LookedChange; was?: string; was_formula?: string; cut?: boolean };
export type LookedParagraph = { at: string; area: "body" | "header" | "footer" | "footnotes" | "endnotes" | "slide" | "slide_notes"; slide?: number; level?: number; table?: { number: number; row: number; column: number }; shows?: string; change?: LookedChange; was?: string; cut?: boolean };
export type NotShown = { what: "comment" | "tracked_change" | "chart" | "picture" | "drawing" | "pivot" | "file_inside" | "macro" | "no_result" | "link_outside" | "other"; count?: number; parts?: string[] };
/** Something that changed without a mark on a cell or a paragraph. `count` only for charts, pictures and files inside. */
export type UnseenChange = { what: "formatting" | "hidden" | "comment" | "tracked_change" | "chart" | "picture" | "drawing" | "pivot" | "file_inside" | "macro" | "link_outside" | "other"; change: "new" | "changed" | "gone"; count?: number };
export type UnopenedWhy = "too_large" | "locked" | "old" | "damaged";
/** A part of a file for Excel, Word or PowerPoint, in words. `next` is where the rest begins. */
export type FileLook = {
  name: string;
  size: number;
  sha256?: string;
  kind: "excel" | "word" | "powerpoint" | "office" | "pdf" | "other";
  unopened?: { why: UnopenedWhy; says: string };
  sheets?: { name: string; hidden?: boolean; cells: number; formulas?: number; changed?: number; gone?: boolean }[];
  slides?: { number: number; title?: string; hidden?: boolean }[];
  sheet?: string;
  from?: number;
  cells?: LookedCell[];
  paragraphs?: LookedParagraph[];
  next?: number;
  not_shown?: NotShown[];
  signed?: boolean;
  search: "all" | "beginning" | "nothing";
  not_compared?: "new" | "other_kind" | "old_unopened";
  /** Empty if nothing else changed, and missing if nothing was compared. */
  unseen_changes?: UnseenChange[];
};
/** `GET /v1/page/look` */
export type FileLooked = { id: Id; key: string; version: number; since?: number; file: FileLook };

/** `POST /v1/do/key.add`: a key for a person. `secret` stands only here. */
export type KeyMade = { secret: string };

/** `POST /api/join`: the computer that shows a code and waits. The name is its own word for itself. */
export type Computer = { computer: string | null; ends_at: string };

/** The sign, the colour behind it and the cover of a page. What is missing goes by the rule of the app. */
export type Face = {
  icon?: string;
  color?: "grey" | "red" | "orange" | "yellow" | "green" | "teal" | "blue" | "pink";
  cover?: "shelf" | "field" | "stripes" | "sea" | "dots";
  /** An image of the space in the place of a cover. Only an opened page says it. */
  picture?: string;
};

/** What a list says of a page. `id` stays when it moves. Without `opens` it is no text, and the pages of today show it.
 * `about` is the first sentence of its text. */
export type Listed = { id?: string; title: string; about?: string; opens: boolean; table?: boolean; whole?: "table" | "tasks" | "pages"; version: number; by: Author; at: string; checked?: unknown } & Face;

/** `GET /api/pages`: what stands directly in a place. A place without a page is a folder, and `written` is its name outside.
 * `is_collection`: its pages are the rows of its views, so the side does not show them. */
export type Places = { places: { key: string; page: Listed | null; below: number; written: string | null; is_collection?: boolean }[]; total: number };


/** `GET /api/pages/find`. `drafts` are results of work that have no place yet. They are not counted in `total`. */
export type Found = { found: (Listed & { key: string; line: string | null; place?: { path?: string; at: string } })[]; total: number; files_wait?: number; tasks?: { key: string; title: string; page?: string }[]; drafts?: (Listed & { key: string; line: string | null; work: { page: PageAt & { id?: Id }; title: string } })[] };

/** `GET /v1/page/versions`: the newest first. What one person saved within a short time is one line, up to `version`. */
export type Versions = { id: Id; key: string; upto: Commit; complete: boolean; versions: { version: number; from: number; by: Author; at: string; folder?: string }[] };

/** How far one can rely on a thing: a person said yes, nobody looked yet, it waits for a yes, or what it rests on is newer. */
export type GraphStanding = "approved" | "nobody" | "waits" | "refused";
export type GraphThing = {
  key: string;
  id?: Id;
  title: string;
  kind: "page" | "value" | "task" | "agent" | "person" | "mandate";
  /** The first part of its key. */
  place: string;
  icon?: string;
  /** Tasks and people have none. */
  standing?: GraphStanding;
  /** Not from the server: it waits, and Today asks this person nothing about it. */
  isApart?: true;
  /** Something below it has a newer version, through all levels. An approved page can be out of date too. */
  out_of_date?: boolean;
  /** The newest one, of which `standing` and `waits_value` speak. */
  version?: number;
  /** Only a value has these: what counts now, and what waits for a yes. */
  value?: string;
  waits_value?: string;
};
/** `from` and `to` are places in `things`: the first rests on the second, links to it, was made by it or approved by it.
 * A line that is `behind` holds an older version than the newest. */
export type GraphLine = { from: number; to: number; kind: "rests" | "links" | "made" | "approved"; behind?: boolean };
/** `GET /v1/graph`: what this reader may see of a space, or of one place in it, and the lines between that. If there is too
 * much, there are no things, or only those of the place without what they are tied to elsewhere. */
export type Graph = { things: GraphThing[]; lines: GraphLine[]; total: number; complete: boolean; upto: Commit };

/** `GET /api/favourites` */
export type Favourites = { favourites: { key: string; page: Listed | null; written: string | null }[] };

/** `GET /v1/trash`: the newest first. `next` leads to those that were thrown away before. */
export type Trash = { pages: ({ id: Id; key: string; version: number; by: Author; at: string; title: string; opens: boolean; file: string | null } & Pick<Face, "icon" | "color">)[]; total: number; upto: Commit; complete: boolean; next?: string | null; unreadable?: { key: string; problem: string }[] };

/** `GET /v1/spaces`: those that this browser is signed in to. */
export type Spaces = { spaces: { address: string; name: string; you: string; role: Role }[] };

/** `POST /v1/spaces`. Nobody can read the secret a second time. */
export type SpaceMade = { address: string; name: string; you: string; secret: string };

/** The exact version of a page or a fact. */
export type PageAt = { id?: string; key: string; version: number };
/** What `place.move` moved. None of the pages has a new version, and `needs_yes` are those whose yes does not count there.
 * The others are left out if there are none: open tasks that still belong at the old address, mandates that work there now
 * or do not any more, files of a folder outside that go along, and pages that somebody wrote at the old address meanwhile. */
export type MovedPlace = { moved: PageAt[]; needs_yes: string[]; tasks?: string[]; mandates_new?: string[]; mandates_gone?: string[]; files?: string[]; stayed?: string[] };
/** Somebody wants an approved page in the `trash`, or one that a person threw away `back`. */
export type Asks = "trash" | "back";
/** What went to the trash with `place.trash`, or came out of it with `place.restore`. `waits` stays where it is until a person says yes. */
export type TurnedPlace = { pages: PageAt[]; waits?: PageAt[] };
export type TurnedPage = PageAt & { waits?: boolean };
/** What a page says of its own sign. Only a page that says something is named. */
export type Look = Pick<Face, "icon" | "color"> & { table?: boolean };
/** What people call the pages that a line is about, and their signs, by key. */
type Named = { called?: Record<string, string>; looks?: Record<string, Look> };

/** One of several lists in an answer. `total` counts also what is not there. */
export type Few<One> = { list: One[]; total: number; complete: boolean; next?: string | null };

/** Something that needs the yes of a person. For `steps` the key is not that of their page. `place` is where that puts a draft. `why` is the reason why a mandate left it. */
export type NeedsYes = PageAt & Named & { kind: "result" | "agent" | "folder" | "playbook" | "page" | "rule" | "steps" | "mandate" | "stopped" | "check" | "plan"; steps?: number | undefined; questions?: number | undefined; why?: string; checks?: string[]; title: string; by?: string | null; at: string; task?: string | null; place?: string | null; folder?: string | null; trashed?: boolean; asks?: Asks };

/** A task in which an agent asks a person. */
export type AgentAsks = { key: string; version: number; title: string; is: TaskIs; state: string | { waiting: string }; asked_by: string; for?: string | null; changed_at: string; nobody_took?: boolean; own_page?: string | null; asks?: number; held_by?: string; thrown_away?: boolean };

/** What the page calls a property, and the kind and the unit of its values, if somebody said them. */
export type NamedByPage = { called?: string; type?: string; unit?: string };
/** What changed in one page: at most three values, how many more, and whether the title or the text is another. */
export type ChangedPage = { values: ({ name: string; was: Held; now: Held } & NamedByPage)[]; more: number; text: boolean };

export type NewsLine = Named & { at: string } & (
    | { kind: "page"; page: PageAt; title: string; by?: string | null; trashed?: boolean; changed?: ChangedPage }
    | { kind: "folder"; folder: string; pages: number; changed?: number; trashed?: number }
    | { kind: "answer"; page: PageAt; question: string; by?: string | null }
    | ({ kind: "work"; run: string; page: PageAt; title: string; doing?: string } & Happened)
  );

/** What a mandate did on `day`, in one line. `waits` counts what it covers and left because the day was full, or because it is paused or over. */
export type MandateDay = { mandate: string; title: string; day: string; accepted: number; waits: number; paused?: { by: string; at: string; why: string } | null; without_giver?: string; until?: string | null; sample: number; looked: number };

/** An accepted change that a person may look at afterwards. Nothing waits for that. `under` is what people call the mandate. */
export type Sampled = PageAt & { title: string; at: string; mandate: string; under: string };

/** `/v1/accepted`: what a mandate accepted and that still stands. */
export type Accepted = { accepted: MandateChange[]; total: number; complete: boolean; upto: Commit };

/** A change that a mandate accepted or left. `moved` is a value that is no page, and `changed` what is new in a page. */
export type MandateChange = PageAt & { title: string; at: string; checks?: MandateRuling[]; moved?: { was?: unknown; now: unknown }; changed?: ChangedPage; looks?: Record<string, Look> };

/** What one check said about one change. */
export type MandateRuling = { check: string; says: string; why: string };

/** `/v1/left`: what one mandate left to a person, each with the reason of that mandate. */
export type LeftOver = { left: (MandateChange & { stopped: { by: string; why: string } })[]; total: number; complete: boolean; upto: Commit };

/** A part of a sentence about a mandate: words, a place, or a day. */
export type MandateWord = { text: string } | { place: string } | { day: string };
/** `name` is missing if the server does not know the check. Then `says` is what stands in the mandate. */
export type MandateCheck = { name?: string; says: MandateWord[]; but?: string };
/** `says` goes to `/v1/ask/mandate` as it is. Without it nobody can read the mandate. */
export type MandateInWords = { version: number; title: string; says?: MandateSays; words: MandateWord[]; checks: MandateCheck[]; problem?: string; about?: { text: string; by: Author } };
/** What stands in a mandate. The page reads few of these, and sends all of them to `/v1/ask/mandate`. */
export type MandateSays = { until: string; covers: unknown; check?: unknown[]; per_day?: number; sample?: number; over_people?: boolean; corrections?: { allowed: number; of_last: number } };
/** What a person said, and the task that came of it. */
export type AskedFor = { task: string; words: string; by: string };
export type MandatePaused = { by?: string | null; at: string; why: string; corrected?: PageAt[] };

/** One mandate in `/v1/mandates`. Without `approved` nobody gave it, and `waits` is a version that needs a yes. */
export type MandateLine = {
  mandate: string;
  /** The title of the approved version, or else of the one that waits. */
  title: string;
  approved?: number;
  waits?: number;
  given_by?: string;
  given_at?: string;
  suggested_by?: string;
  written_by?: string;
  suggested_at?: string;
  suggested_asked?: AskedFor;
  suggested_plugin?: PageAt;
  /** These and `written_by` are of the approved version, or else of the newest. */
  asked?: AskedFor;
  plugin?: PageAt;
  says?: MandateSays;
  problem?: string;
  /** The approved ones around it, the nearest first. Each of them has to say yes too. */
  around?: string[];
  /** Why another one holds what it would accept. */
  held?: MandateWord[];
  /** What would happen without it. */
  without?: MandateWord[];
  over: boolean;
  /** Why the yes of who gave it does not count any more. It accepts nothing before a new one. */
  without_giver?: string;
  paused?: MandatePaused;
  in_words?: string;
  today: number;
  accepted: number;
  stopped: number;
  corrected: number;
  of_last: number;
};
export type MandateList = { mandates: MandateLine[]; complete: boolean; upto: Commit };

/** `/v1/mandate`: all about one. `changing` is what a person wants different, until the new version is there. */
export type MandateStory = MandateLine & {
  now?: MandateInWords;
  next?: MandateInWords;
  sample: number;
  looked: number;
  changing?: AskedFor & { for?: string };
  called: Record<string, string>;
  /** The words of whoever wrote it, to read. */
  now_words?: Block[];
  next_words?: Block[];
  looks: Record<string, Look>;
  policies: (PageAt & { title: string; about: string | null; only_for?: string[] })[];
  more_policies: number;
  /** A yes to the version that waits gives this back, so that nobody approves what they did not see. */
  shown?: string;
};

/** `/v1/way`: how one accepted version came. */
export type AcceptedWay = PageAt & {
  sources: { source: string; quote?: string }[];
  by: Author;
  at: string;
  checks: MandateRuling[];
  mandate: PageAt;
  /** Those around it that said yes too. */
  around?: PageAt[];
  given_by: string;
  given_at?: string;
};

/** `/v1/ask/mandate`: what a mandate would have done. */
export type Tried = { in_words: string; changes: number; accepted: number; decided: number; stopped: (PageAt & { why: string })[]; mistakes: (PageAt & { refused: boolean })[]; mistakes_total: number; around?: string[]; looks: Record<string, Look> };

/** `/v1/do/mandate.undo`. `upto` is what the person saw, and goes back as `saw`. */
export type Undone = { commit: Commit; done: boolean; back: (PageAt & { again?: number; now?: number })[]; kept: (PageAt & { accepted: number; why: string })[]; rests: PageAt[]; upto: Commit; later?: PageAt[] };

/** `/v1/do/mandate.change`: the version that waits after it. */
export type MandateChanged = { commit: Commit; mandate: string; version: number };

/** `/v1/do/mandate.ask`. Without `for` no agent here can do it now. */
export type MandateAsked = { commit: Commit; task: string; for?: string };

/** `/v1/store/get` for one key: what is stored there, or `null`. The app only looks whether something is. */
export type StoredThere = { records: ({ key: string; version: number } | null)[] };

/** A page as an action names it. Its `id` stays when it moves. */
export type PageNow = PageAt & { id?: Id };

/** One step, as the words of a page say it. `says` is the whole sentence, and `uses` and `to` are pages. Without `who` a person must choose. */
export type PageStep = { says: string; title: string; role?: string; who?: string; uses?: Id; to?: Id; is_yes?: boolean };
/** What was read from a page, who read it, and at which versions. The page itself comes first in `read_from`. */
export type PageStepsRead = { read_from: { page: Id; version: number }[]; lead?: string; steps: PageStep[]; read_by: string; read_at: string };
/** `version` is that of the steps, and not that of the page. `nobody_signs` is what to say if no step is a yes. */
export type StepsAt = { version: number; steps: PageStepsRead; nobody_signs?: string };

/** `/v1/page/steps`: the steps that new work follows, those that wait for a yes, and how much work is at each. `is_older`:
 * the words changed since a person decided. `run` is there on the page of one work, and `is_list` on the page that lists it. */
export type PageSteps = { page: PageNow; approved?: StepsAt; waits?: StepsAt; is_older: boolean; at?: number[]; beside?: number; run?: string; is_list?: boolean };

/** `/v1/do/steps.read`. `unsure` is what was not understood, with the step counted from 1. */
export type StepsRead = { commit: Commit; page: PageNow; steps: PageStepsRead; version?: number; is_new: boolean; unsure: { step: number; why: string }[]; nobody_signs?: string };
/** `/v1/do/steps.decide` */
export type StepsDecided = PageSteps & { commit: Commit };

/** `/v1/steps`: the pages with approved steps. `going` is how much work follows one now. */
export type Followable = Pick<Named, "looks"> & { page: PageNow; title: string; steps: number; going: number };
export type FollowableList = { pages: Followable[]; complete: boolean; next?: string; upto: Commit; unreadable?: { key: string; problem: string }[] };

/** `running`: an agent has its turn. `waits`: only a person can go on. */
export type WorkStage = "running" | "waits" | "done" | "stopped";
/** One work that follows a page. `step` is the name of the step that it is at, `doing` that step in a few words, and `who` has it. `about` is the first sentence of its text. `trashed`: its page is in the trash, and a list leaves it out. */
export type WorkAt = { page: PageNow; title: string; stage: WorkStage; step?: string; doing?: string; who?: string; about?: string; trashed?: boolean };

/** One line of `/v1/runs`, and what each `/v1/do/run.…` answers. `playbook` is what the work keeps: for a page its steps, at one version. */
export type RunLine = { run: string; playbook: PageNow; scope: string; stage: "going" | "kept" | "skipped" | "stopped"; started_by: string; started_at: string; decide?: PageAt[]; work?: WorkAt };
export type RunChanged = RunLine & { commit: Commit };
/** `/v1/runs`: the newest first. With `of` only the work that follows this page, or that was made below it. */
export type RunList = { runs: RunLine[]; complete: boolean; next?: string; upto: Commit; unreadable?: { key: string; problem: string }[] };

/** `/v1/do/run.follow`: the page of the new work, and the page that lists all of its kind. */
export type Followed = { commit: Commit; run: string; page: PageNow; list: PageNow; steps: PageNow; tasks: Record<string, string> };

/** What a person said when they stopped a work or left a step out. */
export type SaidWhy = { by: string; at: string; why: string };
/** One result, at its newest version. `is_draft` can go to a `place`, and any other is there already. Without a place it stays with the work. */
export type Result = { what: PageNow; title: string; is_draft: boolean; place?: string; chosen_by?: string; why?: string };
export type StepStage = "ready" | "blocked" | "claimed" | "undecided" | "waiting" | "passed" | "skipped" | "dropped";
/** One step of a work. `name` is what an action takes, such as `step-4`. */
export type RunStep = { name: string; title: string; says?: string; task: string; stage: StepStage; is_yes?: boolean; for?: string; by?: string[]; gave?: PageNow[]; made?: Result[]; stays?: (PageAt & { why: string })[]; blocked_by?: string[]; decide?: PageAt[]; not_for?: string[]; why?: string; skipped?: SaidWhy; noes?: number };
/** `to` is the earlier step, or who has the step now. */
export type Happened = { what: "started" | "taken" | "done" | "signed" | "given" | "refused" | "sent_back" | "skipped" | "stopped"; at: string; by: string; step?: string; to?: string; why?: string; gave?: PageNow[] };
/** `/v1/run`: `sign` is what the next yes is about, and a signature names each of them. */
export type RunStory = RunLine & { works_on: Record<string, string>; why?: string; steps: RunStep[]; sign?: Result[]; stopped?: SaidWhy; happened?: Happened[] };

/** What the actions of work take: `/v1/do/` and the name. */
export type WorkAct = {
  "steps.read": { key: string; saw?: number; try?: boolean };
  /** `saw` is the version of the steps. A no needs a `text`. */
  "steps.decide": { key: string; saw: number; what: "approve" | "refuse"; text?: string };
  "run.follow": { key: string; line: string; list?: string };
  "run.give": { run: string; step: string; to: string };
  "run.done": { run: string; step: string; note?: string };
  /** Names each result that was seen, and where it goes. Without a place it stays with the work. */
  "run.sign": { run: string; step: string; results: { key: string; saw: number; place?: string }[]; note?: string };
  "run.send_back": { run: string; to: string; why: string };
  "run.place": { run: string; result: string; saw: number; place?: string };
  "run.stop": { run: string; why: string };
};

/** A step of work that waits for this person, or for nobody in work that they started. `is_yes`: they sign it. */
export type WaitsForMe = WorkAt & { run: string; is_yes?: boolean; why?: string; at: string };

/** `/v1/today`: what a person has to look at. `own` is what they changed after their own yes, and `stopped` what a mandate left to them. */
export type Aside = { key: string; version: number; title: string; until: string };
/** `/v1/today/past`: what this person decided and finished on a day that is over, and what mandates did then. */
export type PastDay = { day: string; decided: JournalEntry[]; decided_total: number; finished: JournalEntry[]; finished_total: number; without: { mandate: string; title: string; accepted: number; some: PageAt[] }[] };

/** A view that does not work any more, until somebody changes it. */
export type ViewInNeed = { view: string; title: string; why: string };

/** An open thread in which somebody named this person, who has said nothing since. */
export type Mentioned = { thread: string; page: PageAt; by: string; at: string; text: string };

/** What this person has put aside is in none of the other lists. `briefs` are those whose pages wait for them. A server that cannot do it does not name `aside`. */
export type Today = { views?: ViewInNeed[]; aside?: Aside[]; aside_total?: number; mentions?: Mentioned[]; mentions_total?: number; briefs?: BriefShown[]; stopped?: Few<NeedsYes>; mandates?: MandateDay[]; sample?: Sampled[]; yes?: Few<NeedsYes>; own?: Few<NeedsYes>; mine?: Few<WaitsForMe>; questions?: Few<AgentAsks>; news?: Few<NewsLine>; upto: Commit; complete: boolean; unreadable?: { key: string; problem: string }[] };

/** One act. `folder` is the one outside that brought all of its pages. */
export type JournalEntry = Named & { at: string; by: string; act: "did" | "learned" | "not_sure"; title: string; words?: string; pages?: PageAt[]; folder?: string | null; task?: string | null; under?: string | null; judged?: "approved" | "let_on" | "refused" | "waiting" | null; trashed?: boolean; asks?: Asks; changed?: ChangedPage };

/** `/v1/journal`: a part of it, the newest first. */
export type Journal = { entries: JournalEntry[]; upto: Commit; complete: boolean; next?: string | null; unreadable?: { key: string; problem: string }[] };

/** Who works on a task, in which of their windows, and until when. */
export type Claimed = { by: string; instance: string; until: string; agent?: PageAt | null };
export type TaskState = "open" | { claimed: Claimed } | { waiting: string } | "done" | { dropped: string };
export type Stage = "ready" | "blocked" | "claimed" | "waiting" | "done" | "dropped";

/** Where a task stands, in one word for people. */
export type TaskIs = "to_do" | "in_work" | "waits" | "done" | "dropped";
/** What a task says to people: the page where it stands, the page that it was opened as, its last day, and what came out of
 * it. While it is `writing`, a person has not handed it over. A server of before says none of it. */
export type TaskForPeople = { is?: TaskIs; writing?: boolean; page?: string | null; own_page?: string | null; until?: string | null; made?: PageAt[]; asks?: number; held_by?: string; thrown_away?: boolean };

/** One task in a list. `decide` is what needs a yes before the work goes on, and `missing` what it should have given. */
export type TaskLine = PageAt & { title: string; state: TaskState; asked_by: string; for?: string | null; scope?: string | null; changed_at: string; blocked_by?: string[]; decide?: PageAt[]; missing?: string[]; note?: string; not_for?: string[]; question?: unknown; step?: unknown } & TaskForPeople;

/** `/v1/tasks`: a part of them, the newest first. Only the first part has the names, with how many tasks each has. */
export type Tasks = { lines: (TaskLine & { stage: Stage })[]; total: number; counts: Partial<Record<Stage, number>>; agents?: Record<string, number>; askers?: Record<string, number>; scopes?: Record<string, number>; upto: Commit; complete: boolean; next?: string | null; unreadable?: { key: string; problem: string }[] };

/** What stands in a task. A claim fixes `inputs` and the pages in `applies`. A draft waits in `drafts` until a yes puts it
 * at its `place`, and then it `stands` there. One that `stays` came from a step: there `place` is only what its agent wished
 * for, and the steps or the choice of a person count. */
export type Task = {
  title: string;
  goal: string;
  state: TaskState;
  asked_by: string;
  asked_at: string;
  for?: string | null;
  scope?: string | null;
  reason?: string | null;
  note?: string;
  tries: number;
  needs_yes?: boolean;
  inputs?: { key: string; version?: number | null; newest?: boolean }[];
  outputs?: PageAt[];
  drafts?: { key: string; place: string; stands?: PageAt | null; stays?: boolean; chosen?: { place?: string | null; by: string } | null }[];
  applies?: (PageAt & { approved: boolean })[];
  locks?: string[];
  asked: number;
  depth: number;
  after?: string[];
  /** The plan that somebody wants for it. `/v1/job` has it as a whole. */
  plan?: { page?: string } | null;
  given?: unknown;
  gives?: unknown;
  held_by?: { by: string; instance: string; at: string }[];
  /** The page that it follows, and the plan that it comes from. */
  follows?: { page: string } | null;
  planned?: { plan: PageAt } | null;
  number?: unknown;
  tips?: unknown;
  earlier?: unknown;
  parent?: unknown;
};

/** One version of a task. */
export type TaskStep = { version: number; at: string; by: Author; state: TaskState; note?: string };

/** `/v1/task`: one task with all that comes before and after it. */
export type TaskStory = { task: Task; line: TaskLine & { stage: Stage }; steps: TaskStep[]; above: TaskLine[]; below: TaskLine[]; beside: TaskLine[]; beside_more: number; arrows: { from: string; to: string; asked: boolean }[]; cut: boolean };

/** `POST /v1/do/task.assign` takes several of these, and makes all or none. */
export type NewTask = { name: string; title: string; goal: string; after: string[]; for?: string; page?: string; until?: string; scope?: string; inputs?: { key: string }[]; needs_yes?: true };
export type Assigned = { commit: Commit; tasks: string[]; existed?: unknown; held?: unknown };

/** What the values of a property are. */
export type Kind = "words" | "number" | "date" | "check" | "choice" | "many" | "page" | "status" | "date_time" | "who" | "file";
/** A property in a collection. `name` is its word in the pages, and `called` what people call it. */
export type Column = { name: string; id: string; called: string; kind: Kind; empty?: boolean; values?: string[]; choices?: { id: string; word: string }[]; unfit?: number; unit?: string; worked_out?: true };
/** Who approved a page. `look` says that something changed since. */
export type Checked = { by?: string | null; at: string; look: boolean; no_yes: boolean };
/** A page in a collection. `both` has the properties for which it has two words that say different things. */
export type RowOf = Omit<Listed, "checked"> & { key: string; checked?: Checked; fields: Record<string, Held>; both?: Record<string, { name: string; held: Held }[]>; unfit?: string[] };
export type RowGroup = { name: string | null; count: number; rows: RowOf[]; next?: string };
/** `/v1/ask/rows`. What a view is stands in `views/view.ts`. */
export type Rows<View = unknown, Property = unknown> = {
  groups: RowGroup[];
  many: number;
  month: string | null;
  all: number;
  total: number | null;
  /** Nobody can say of these whether they are in the view. */
  unclear?: { count: number; rows: RowOf[]; next?: string };
  /** What the view asks for and is gone. Then there are no rows. */
  gone?: { message: string; by?: Author; at?: string }[];
  columns: Column[];
  saw: number | null;
  view: View;
  collection: { format: number; properties?: Property[]; views?: View[] };
  writes: boolean;
  problem?: string;
  upto: Commit;
  complete: boolean;
  next?: string | null;
  unreadable?: { key: string; problem: string }[];
};
/** `/v1/do/collection.change`. */
export type ChangedCollection<View = unknown> = { commit: Commit; saw?: number; tried: boolean; collection?: { format: number; properties?: unknown[]; views?: View[] } };

/** `POST /v1/ask/names`: what people call these things. */
export type Called = { names: Record<string, string> };

/** Any refusal. `code` never changes, and `message` says what to do. */
export type Refused = { code: string; message: string };

/** The same, if someone else was faster with this value. */
export type FieldRefused = Refused & { now: Held };

/** Something that an agent learned. */
export type Tip = { title: string; when: string; do: string; why: string; not_when?: string; ends_if: string };
export type TipLine = {
  key: string;
  /** The approved version, or else the newest. */
  version: number;
  /** Who gets it with a task: every agent, only its writer, or nobody. */
  reach: "proven" | "shadow" | "retired";
  why?: string;
  waits?: number;
  by?: string;
  helped: number;
  judged: number;
  tip: Tip;
  used_by: { name: string; tasks: number; owner: string | null }[];
  /** A newer version that waits for a person. */
  newer: { version: number; by: string | null; tip: Tip } | null;
};
/** The part of `GET /v1/inbox` that says which values nobody approved or refused: the oldest, and how many there are.
 * Only who may approve is told. */
export type Undecided = { person?: { facts: { key: string; version: number }[]; facts_total: number; /** What agents learned and nobody approved or refused. Left out if there is none. */ tips_total?: number } };
/** `GET /api/doubts`: results to look at again, each with the tip that its task used and that a person refused. */
export type Doubt = { key: string; version: number; because: { key: string; version: number } };
export type Doubts = { doubted: Doubt[] };
export type Tips = { tips: TipLine[]; scopes: Record<string, number> };

/** What logged in through whoever asks. */
export type AgentLogin = { id: string; name: string; made_at: string };
export type ComputerLogin = AgentLogin & { kind: "computer"; computer: string | null; ends_at: string | null; agents: AgentLogin[] };
export type Logins = { logins: ComputerLogin[]; agents: AgentLogin[]; complete: boolean; upto: Commit };

/** A key as it can be shown. It cannot be used to ask for anything. */
export type KeyLine = {
  id: string;
  workspace: string;
  name: string;
  role: Role;
  made_at: string;
  ends_at: string | null;
  ended_at: string | null;
  parent: string | null;
  owner: string | null;
  computer: string | null;
};
export type Keys = { keys: (KeyLine & { kind: "hand" | "computer" | "agent" })[]; yours: string; complete: boolean; upto: Commit };
/** `earlier` says what to know before somebody gets it, if this name had a key before. */
export type MadeKey = { commit: Commit; key: KeyLine; secret: string; earlier?: string };

/** `/api/page/under`: what stands under a page. `kept` is the version of the page that an answer went into. */
export type Under = {
  questions: {
    question: string;
    version: number;
    about: number;
    text: string;
    asked_by: string;
    asked_at: string;
    for: string;
    heard_at?: string;
    quiet: boolean;
    stage: string;
    answer?: { text: string; by: string; at: string; rests_on?: PageAt[] };
    work?: string[];
    doc?: Doc;
    links?: Page["links"];
    kept: number | null;
  }[];
  total: number;
  newest: number | null;
};

/** Something that was said in a thread, by a person or an agent. An answer has `doc`, its words as they are drawn. */
export type ThreadSaid = {
  key: string;
  version: number;
  by: string;
  at: string;
  text: string;
  mentions?: string[];
  is_answer?: boolean;
  rests_on?: PageAt[];
  work?: string[];
  doc?: Doc;
  links?: Page["links"];
  kept?: number | null;
};
/** An agent that was asked in a thread and has not answered. */
export type ThreadAsked = { agent: string; question: string; stage: string; heard_at?: string; quiet: boolean };
/** What people and agents say about a page, or about words of it. The first one began it. */
export type Thread = { thread: string; about: number; at?: PlaceIn; said: ThreadSaid[]; asked?: ThreadAsked[]; resolved?: { by: string; at: string }; may_resolve: boolean };
/** `GET /v1/page/threads`: the open ones or those that are resolved, the one that began last first. */
export type Threads = { threads: Thread[]; open: number; resolved: number; newest: number | null };

/** An approved policy, as it was when a person approved it. Without `only_for` it is for everyone. `unclear` names the days that nobody can read. */
export type Policy = PageAt & { title: string; look?: Look; only_for: string[]; stands: "now" | "later" | "ended"; from?: string; until?: string; unclear?: string[]; approved_by?: string; approved_at: string; newer_waits?: boolean };

/** A version below `policies` that nobody decided on. `is_newer` says that an approved one holds until then. */
export type OpenPolicy = PageAt & { title: string; look?: Look; by?: string; at: string; is_newer: boolean; trashed?: boolean };

/** Something that always needs a person. Both words go on a sentence. */
export type FixedRule = { about: "rules" | "agents" | "rights" | "decided" | "waits"; words: string; needs: string };

/** Something that each page of a kind has. With `says`, nobody writes its value: it is worked out as `says` tells. What is `locked` is needed by Factkeep itself. */
export type KindProperty = { id: string; name: string; field: string; type: Kind; choices?: { id: string; word: string; removed?: boolean }[]; min?: number | null; max?: number | null; to?: string | null; unit?: string | null; formula?: string | null; from?: unknown; says?: string | null; needed?: boolean; locked?: boolean; unfit?: number };
/** What must hold between the values of one page. `says` is its formula with the names of now. `meanwhile` is the approved one, which goes on as long as a changed one waits. `rests` is the approved one if it can no longer be worked out. */
export type KindCheckShown = { id: string; words: string; holds: string; says: string; stands: "waits" | "counts"; meanwhile?: { words: string; says: string }; rests?: { words: string; misses: string } };
/** Something that a kind does. `rule_says` is its rule in plain words. A `note` does nothing by itself. */
export type KindDoes = { id: string; words: string; on: boolean; rule?: unknown; stands: "note" | "asked" | "waits" | "counts"; rule_says?: string | null; locked?: boolean; makes_task?: boolean; last_task?: string | null };
export type KindFrom = "factkeep" | { plugin: string } | { set: string } | { made: Author };
/** One kind of pages: what it has, does and begins with. `saw` goes with each change, and `at` is where its card stands. */
export type KindShown = {
  key: string;
  version?: number | null;
  saw?: number | null;
  name: string;
  icon?: string | null;
  color?: string | null;
  from: KindFrom;
  has: KindProperty[];
  does: KindDoes[];
  checks?: KindCheckShown[];
  works: { key: string; title: string; mandate?: boolean }[];
  pages: number;
  places: string[];
  begins: string;
  at?: [number, number] | null;
  problem?: string | null;
};
/** `GET /v1/kinds`, all of it. */
export type KindList = { kinds: KindShown[]; sets: { name: string; icon: string; kinds: string[] }[]; writes: boolean };
/** `/v1/do/kind.make` and `/v1/do/kind.change`. */
export type ChangedKind = { commit: Commit; kind?: KindShown };
export type TookSet = { commit: Commit; made: string[]; there?: string[] };
/** `/v1/do/kind.put_back`: `stay` are those with pages or with changes, each with the reason. */
export type PutSetBack = { commit: Commit; gone: string[]; stay?: { key: string; why: string }[] };
/** The kind of a page, and pages that lead to it by a property of their kind. */
export type OfKind = { key: string; name: string; icon?: string | null; own: boolean };
export type LedHere = { kind: string; name: string; property: string; pages: { key: string; title: string; icon?: string | null }[]; total: number };

/** One kind of pages, as the list at the side needs it. The server says more, which the page of the kinds reads. */
export type KindAtSide = { key: string; name: string; icon?: string; color?: string; from: "factkeep" | object; pages: number };

/** `/v1/trust`: the policies, what waits there, and what always needs a person. `more` counts the pages that it says nothing of. */
export type Trust = { policies: Policy[]; waiting: OpenPolicy[]; more: number; rules: FixedRule[]; approvers: string[]; complete: boolean; upto: Commit; unreadable?: { key: string; problem: string }[] };

/** `GET /v1/bundle/pages`: the pages that approved plugins bring. `shows` is a part of this app. */
export type BundlePages = { pages: { bundle: string; name: string; title: string; shows: "agents" }[]; complete: boolean; upto: Commit };

/** Why an agent takes no work. If it has not `arrived`, the agent may still work. */
export type Halt = { off?: boolean; by: string; at: string; why?: string; arrived: boolean };
/** What an agent used today, and its limits, which are set at its computer. */
export type Uses = { tokens: number; tokens_per_day: number; spent?: boolean; failing?: boolean; minutes: number; starts_per_day: number; memory_mb: number; disk_mb: number; hosts?: string[] };
/** `GET /v1/work`: what an agent does right now. The server holds it in memory, and forgets it when it starts anew. */
export type Work = { runs: boolean; at?: string; told_at?: string; steps: { id: string; what: string; is: "runs" | "done" | "failed" }[]; uses?: Uses; computer?: string };
/** `GET /v1/bundle/agents`: the agents that a plugin runs. */
export type HarnessAgents = { bundle: string; agents: { agent: string; halted?: Halt; heard_at?: string; work: Work }[] };

export type Saying = { words: { text: string; now?: boolean } } | { stop: { why?: string } } | { go_on: Record<string, never> } | { off: Record<string, never> } | { on: Record<string, never> };
export type Heard = { waits: Record<string, never> } | { given: { at: string } } | { done: { at: string; text?: string } } | { lost: { at: string; why: string } };
export type MessageLine = PageAt & { says: Saying; by: string; at: string; state: Heard };
/** `GET /v1/messages`: the talk with one agent, the newest hundred, the oldest of them first. */
export type Messages = { agent: string; halted?: Halt; messages: MessageLine[]; more?: boolean; heard_at?: string; quiet?: boolean };
/** One tool of a plugin: what it answers, and the places whose pages it gets. */
export type PluginTool = { about: string; reads?: string[]; run?: string[]; agent?: string | null };
/** When a plugin asks by itself: each day at `at` in UTC, or when something in `scope` changed or got its yes. */
export type PluginTrigger = { on: string; ask?: string; at?: string; scope?: string; question?: string };
/** One question to a plugin, and how it ended. */
export type PluginAsked = { task: string; tool?: string; title: string; asked_by: string; asked_at: string; stage: Stage; why?: string; refused?: boolean };
/** What it asked by itself today, and why it does not any more. Only a new yes ends too many failures. */
export type PluginAsks = { asked: number; most: number; last: PluginAsked[]; stopped: { by: "failures" | "day" | "depth"; why: string } | null };
export type PluginVersion = {
  version: number;
  state: "approved" | "let_on" | "refused" | "waiting";
  by: string | null;
  at: string;
  decided_by?: string;
  decided_at?: string;
  bundle?: { name: string; version: string; tools: Record<string, PluginTool>; triggers: Record<string, PluginTrigger> };
  problem?: string;
};
/** `GET /v1/plugins`: the tools that the team added. The version that answers stands first, and then a newer one. */
export type PluginLine = { key: string; versions: PluginVersion[]; problem?: string; answered: number; failed: number; open: number; last: PluginAsked[]; triggers?: Record<string, PluginAsks>; seen: { by: string; at: string } | null };
export type PluginList = { plugins: PluginLine[] };

/** `/v1/my-tasks`: the tasks of this person, each once. */
export type MyTasks = { this_week: TaskLine[]; this_week_total: number; later: TaskLine[]; later_total: number; asked: TaskLine[]; asked_total: number; done: TaskLine[]; done_total: number; days?: TakeForDay[] };
/** `/v1/do/today.take`: a task for a day, which only this person learns of. Without `day` it is taken for none. */
export type TakeForDay = { task: string; day?: string };
/** `/v1/do/task.move`. `undo` is the request that takes it back. */
export type MoveTask = { task: string; saw: number; to: TaskIs; note?: string; for_nobody?: boolean; writing?: boolean };
export type MovedTask = { line: TaskLine; undo?: MoveTask };
/** `/v1/do/task.change`: only what is named changes, and `null` takes it away. */
export type ChangeTask = { task: string; saw: number; title?: string; goal?: string; for?: string | null; page?: string | null; until?: string | null; follows?: string | null; add_boxes?: boolean };
export type ChangedTask = { line: TaskLine; undo: ChangeTask; works_by_older?: string };
export type OpenedTask = { line: TaskLine; page: PageAt };

/** `/v1/today/one`: what a yes to this changes since `before`, the approved version. Without it, a yes is for all of it. */
export type WaitingOne = NeedsYes & { before?: number; changes?: ({ property?: string; before?: string; after?: string } & NamedByPage)[]; more: number; reason?: string; reaches?: PageAt[]; reaches_total: number; from?: PageAt[]; holds_up?: { task: string; title: string; for?: string | null }[]; shown?: string };
/** `/v1/today/alike`: small changes of the same properties by one agent. Each has a yes of its own. */
export type Alike = { by: string; properties: string[]; of: WaitingOne[] };
export type AllAlike = { groups: Alike[] };
/** `/v1/do/page.decide`. `decision` names what can be taken back. */
export type DecidedPage = PageAt & { decision?: PageAt; stands?: PageAt };

/** One page that an agent would write, or that a person asks for. */
export type BriefPage = { key: string; title: string; about?: string };
/** `/v1/brief`, and what each act on one gives: what a person needs, and the pages that an agent suggests for it. `quiet`
 * says that the server has not heard of the agent for more than a day. */
export type BriefShown = {
  brief: string;
  version: number;
  is: "asked" | "thinks" | "suggested" | "writes" | "written" | "dropped";
  text: string;
  place: string;
  /** Nobody as long as the team has not decided who does it. */
  for?: string | null;
  heard_at?: string;
  quiet: boolean;
  pages: BriefPage[];
  note?: string;
  writes?: string;
  reads?: string;
};
/** `/v1/briefs`: those that this person began and that still wait for an agent or for them. */
export type Briefs = { briefs: BriefShown[] };

/** One thing that a hand-in makes different, in a sentence of the server. `look` says that a person must look at it closely:
 * it decides something by itself, or takes something away. */
export type WillDiffer = { how: "new" | "changed" | "gone"; key: string; says: string; more?: string[]; look: boolean };
/** `/v1/hand-ins`: what somebody handed in as files of a space, as far as this person may read it. `closed` and `stuck` are
 * sentences that say why there is no yes. `ended` is there when somebody decided it. */
export type HandInShown = PageAt & { title?: string; by?: string; at: string; differs?: WillDiffer[]; texts?: { what: string; before?: string; now: string }[]; closed?: string; stuck?: string; ended?: { how: "yes" | "no" | "withdrawn"; by: string; at: string; text?: string }; basis?: string };
export type HandIns = { hand_ins: HandInShown[]; unreadable?: { key: string }[] };
/** `/v1/hand-in`. A yes sends `shown` back, so that it holds only for what stood there. */
export type HandInRead = HandInShown & { shown: string };

/** For whom a person trusts the scripts of one version. */
export type TrustFor = "me" | "everybody";

/** What a page in HTML is: a page, or a view in HTML. */
export type ScriptKind = "page" | "view";

/** `GET /v1/trust/script`: the page or view whose scripts are asked about, at one version. `as_of` is a view of a past day. */
export type ScriptTrustAsk = { key: string; version?: number; as_of?: boolean };

/** `POST /v1/do/trust.set`: gives or takes back trust in the scripts of one exact version. Only a person can. */
export type TrustSet = { key: string; version: number; for: TrustFor; trusted: boolean };

/** Who may give trust in this version. */
export type ScriptTrustCan = { me: boolean; everybody: boolean };

/** Who trusted this version for everybody, and when. */
export type ScriptTrustBy = { by: string; at: string };

/** One decision about the scripts of a version. */
export type ScriptTrustLine = { version: number; by: string; for: TrustFor; trusted: boolean; at: string };

/** What one read of a view asks for, as `view.toml` names it. */
export type ViewRead = {
  kind?: string;
  below?: string;
  from?: string;
  read?: string;
  over?: { every: "day" | "week" | "month"; last: unknown };
  only?: unknown[];
  sort?: unknown;
  fields: string[];
};

/** `GET /v1/trust/script`: what the scripts of one version are trusted for, and what its page reads and may reach. */
export type ScriptTrustShown = {
  key: string;
  version: number;
  title: string;
  /** Who wrote this version. */
  made_by?: string;
  kind: ScriptKind;
  /** The addresses that its scripts may reach, or `anywhere`. Empty when there is none. */
  may_reach: string[];
  /** What a view reads, by its names in `view.toml`. Empty for a page in HTML. */
  reads?: Record<string, ViewRead>;
  /** Whether whoever runs the server switched scripts off for this space or for all. */
  scripts_off: boolean;
  /** Who may trust this version, for themselves and for everybody. */
  can: ScriptTrustCan;
  /** Whether the viewer gave trust for this version, for themselves or for everybody. */
  mine: boolean;
  /** Whether the viewer gave trust for this version for everybody. */
  mine_for_everybody: boolean;
  /** Who gave trust for everybody, if somebody did. */
  everybody?: ScriptTrustBy;
  /** Whether the scripts run for this viewer now. */
  runs: boolean;
  /** The decisions about this version, the oldest first. */
  decisions?: ScriptTrustLine[];
};

/** `POST /v1/do/trust.set`: the trust as it stands after the decision. */
export type DidScriptTrustShown = ScriptTrustShown & { commit: Commit };

/** What one named read of a view gives, with the reader's rights. */
export type ViewReadShown = { view: string; version: number; name: string; fields: ShownColumn[]; rows: ShownRow[] };

/** A read through the bridge of a frame: its rows and a token that changes when they do. */
export type ViewReadWithToken = ViewReadShown & { token: string };

/** `GET /frame/<ticket>/bridge/read`: the answer of the bridge that runs inside a trusted frame. */
export type FrameReadAnswer = ViewReadWithToken;

/** `GET /frame/<ticket>/bridge/on`: whether the rows of a named read changed since a token. */
export type FrameOnAnswer = { name: string; token: string; changed: boolean };

/** What a known provider or service knows about itself. `get_at` is where a person makes a key. */
export type Recipe = {
  key: string;
  name: string;
  about: string;
  kind: "model" | "service";
  env?: string;
  hosts?: string[];
  protocol?: "anthropic" | "openai";
  base_url?: string;
  models?: string[];
  get_at?: string;
};

/** One entry of the vault. `value` is only for a plain value, and only for a manager. */
export type VaultEntry = {
  key: string;
  name: string;
  kind: "model" | "service" | "secret" | "value";
  recipe?: string;
  env?: string;
  hosts?: string[];
  protocol?: "anthropic" | "openai";
  base_url?: string;
  status: "saved" | "not_set";
  value?: string;
  /** The names of the profiles that use it: through their route for a provider, or as a grant. */
  profiles: string[];
};

/** `GET /v1/vault`: the entries, the known recipes and where the vault lives. */
export type VaultView = {
  where: "keychain" | "server" | "account";
  may_manage: boolean;
  entries: VaultEntry[];
  recipes: { providers: Recipe[]; services: Recipe[] };
};

/** One model of a route, in the order of its fallback. */
export type RouteModel = { provider: string; provider_name: string; model: string };

/** A route: one door, and the models that are tried in order. */
export type RouteView = { key: string; name: string; door: "anthropic" | "openai"; models: RouteModel[]; profiles: string[] };

/** A model provider, as Models shows it. `models` are the suggested model names of its recipe. */
export type ProviderView = { key: string; name: string; recipe: string; status: "saved" | "not_set"; models: string[]; protocol?: string; base_url?: string };

export type UsageLine = { name: string; tokens: number; calls: number };
/** Today's use, in tokens and calls, in all and by route and profile. */
export type UsageView = { tokens: number; calls: number; by_route: UsageLine[]; by_profile: UsageLine[] };

/** `GET /v1/models`: the routes, the providers and today's use. */
export type ModelsView = { router: "local" | "server"; may_manage: boolean; routes: RouteView[]; providers: ProviderView[]; usage: UsageView };

/** What a profile gives an agent: an entry, and whether the agent sees it or only its tools do. */
export type GrantView = { entry: string; name: string; kind: "service" | "secret" | "value"; env: string; how: "environment" | "tools"; hosts: string[] };

/** A profile: one model route, its grants, its effective hosts and the agents that use it. */
export type ProfileView = {
  key: string;
  name: string;
  about: string;
  route?: RouteView;
  grants: GrantView[];
  hosts: string[];
  agents: string[];
  is_default: boolean;
  /** A route exists, all its providers have a saved key, and its door fits a window program. */
  key_ready: boolean;
};

/** `GET /v1/profiles`. */
export type ProfilesView = { may_manage: boolean; profiles: ProfileView[] };

/** `GET /v1/launch?profile=KEY&program=claude|codex`: what a new window would get, with no values. */
export type LaunchPreview = {
  profile: string;
  name: string;
  program: "claude" | "codex";
  program_name: string;
  command: string;
  env: { name: string; about: string }[];
  may_open: boolean;
  why?: string;
};
