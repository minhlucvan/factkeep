import type { View } from "../views/view.ts";

import { isMandate, mandateAddress } from "./words.ts";

/** Questions that several parts ask, written once: whoever changes something says which of them is old. */
export const MEMBERS = "/v1/members {}";
export const AGENTS = "/v1/team/agents {}";
/** What this person asked agents to write, and has not let them write yet. */
export const BRIEFS = "/v1/briefs";
export const briefOf = (brief: string): string => `/v1/brief?${new URLSearchParams({ brief })}`;
export const AT_WORK = "/api/agents";
export const OFFERED = "/v1/offers";
export const setupOf = (agent: string): string => `/v1/agent/setup?${new URLSearchParams({ agent })}`;
/** The folders on computers of which something comes in, each with its rule. */
export const FOLDER_RULES = '/v1/store/scan {"scope":"sys/folders","page":{"limit":100}}';
export const BEGINNING = "/v1/team/beginning {}";
export const PLUGINS = "/v1/plugins";
/** The keys and values that agents may use. */
export const VAULT = "/v1/vault";
/** The model routes, providers and today's use. */
export const MODELS = "/v1/models";
/** One agent's model, grants and hosts: what its Settings → Model & access shows. */
export const accessOf = (agent: string): string => `/v1/agent/access?${new URLSearchParams({ agent })}`;
/** What a new window with an agent would get, and the command to run there. No value is in it. */
export const launchOf = (agent: string, program: "claude" | "codex"): string => `/v1/launch?${new URLSearchParams({ agent, program })}`;
/** How far a question to a plugin is, and its answer. */
export const answerOf = (task: string): string => `/v1/tool-answer?${new URLSearchParams({ task })}`;
/** The texts that begin the work of an agent. */
export const WAYS_TO_START = "/api/start";
export const SPACES = "/v1/spaces";
export const FAVOURITES = "/api/favourites";
/** One part of the tasks. `chosen` narrows them by the names that the server has for it. A cursor belongs to one
 * question, so each part asks the same as the first. */
export const tasksOf = (chosen: Readonly<Record<string, string>>, after?: string | null): string => `/v1/tasks?${new URLSearchParams({ limit: "50", names: "true", ...chosen, ...(after && { cursor: after }) })}`;
export const taskOf = (key: string): string => `/v1/task?${new URLSearchParams({ task: key })}`;
/** The tasks of this person. The day is theirs, which can be another one than that of the server. */
export const myTasks = (day: string): string => `/v1/my-tasks?${new URLSearchParams({ day })}`;
/** What somebody handed in as files of this space. Only who may decide it asks for it. */
export const HAND_INS = "/v1/hand-ins";
export const handInOf = (key: string): string => `/v1/hand-in?${new URLSearchParams({ key })}`;
/** What a yes to one thing that waits would change. */
export const oneWaiting = (key: string): string => `/v1/today/one?${new URLSearchParams({ key })}`;
/** One part of the trash, the newest pages first. A cursor belongs to one question, so each part asks the same as the first. */
export const trashAfter = (after?: string): string => `/v1/trash?${new URLSearchParams({ limit: "50", ...(after !== undefined && { cursor: after }) })}`;
export const TRASH = trashAfter();
/** What people call these pages, or `null` for none of them. */
export const calledOf = (keys: readonly string[]): string | null => (keys.length ? `/v1/ask/names ${JSON.stringify({ keys })}` : null);
export const placesIn = (place: string, after = ""): string => `/api/pages?${new URLSearchParams({ in: place, after })}`;
export const foundBy = (words: string): string => `/api/pages/find?${new URLSearchParams({ words })}`;
/** One page with its text. Without a version it is the newest. */
export const pageOf = (key: string, version?: number): string => `/api/page?${new URLSearchParams({ key, ...(version && { version: String(version) }) })}`;
/** What is stored at one place, whether it is a page or not. The answer is `StoredThere`. */
export const storedAt = (key: string): string => `/v1/store/get ${JSON.stringify({ keys: [key], at: "latest" })}`;
/** What a yes to this version is about. With `since`, what changed after that one has a mark. */
/** Without a version, the newest. */
export const reviewOf = (key: string, version?: number, since?: number): string => `/api/artifact?${new URLSearchParams({ key, ...(version && { version: String(version) }), ...(since && { since: String(since) }) })}`;
/** One value of a page: who wrote it, from what, and what stood there before. */
export const valueOf = (key: string, name: string): string => `/v1/page/value?${new URLSearchParams({ key, name })}`;
/** Who changed a page, and when. */
export const versionsOf = (key: string): string => `/v1/page/versions?${new URLSearchParams({ key })}`;
/** All that is stored of one version. */
export const allOf = (key: string, version: number): string => `/v1/page/content?${new URLSearchParams({ key, version: String(version), all: "true" })}`;
/** What stands directly below the place of this page, from a little before it, so that the page itself is among them. */
export const besidesOf = (key: string): string => {
  const before = key.slice(0, -1);
  return placesIn(key.includes("/") ? key.slice(0, key.lastIndexOf("/")) : "", /[a-z0-9]$/.test(before) ? before : "");
};
/** The pages of a folder in a view. A cursor belongs to one question, so each part has all the same fields. */
export const rowsOf = (asked: { in: string; kind?: string; view?: View; words?: string; month?: string; without?: boolean; limit?: number; cursor?: string }): string => `/v1/ask/rows ${JSON.stringify(asked)}`;
/** All pages of the space, as many as one answer has. */
export const EVERY_PAGE = '/v1/ask/rows {"limit":200}';
/** What is old when this page went to the trash or came back. */
export const touchedBy = (key: string): string[] => {
  const above = key.split("/").slice(0, -1).join("/");
  return [placesIn(above), besidesOf(key), pageOf(key), belowOf(above), belowOf(key), versionsOf(key), FAVOURITES, TRASH];
};
/** All work, also what is over. */
export const ALL_WORK = "/v1/runs";
/** All work that goes on. */
export const GOING_ON = "/v1/runs?going=true";
/** The things of a space and the lines between them, or those of one place. */
export const graphOf = (place?: string | null): string => `/v1/graph${place ? `?${new URLSearchParams({ in: place })}` : ""}`;
/** What agents learned, in one place or in all. */
export const tipsOf = (scope: string): string => `/api/tips?${new URLSearchParams({ scope })}`;
/** What this login should look at. Of it the app takes only the values that nobody decided on. The answer is `Undecided`. */
export const INBOX = "/v1/inbox";
/** Every result that was made with a tip that a person refused later. The answer is `Doubts`. */
export const DOUBTS = "/api/doubts";
export const ACTIVITY = "/api/activity";
export const LOGINS = "/v1/logins";
export const KEYS = "/v1/keys";
/** What lies in a page, in its first view. Whoever asks it together with the text shows both at once. */
export const belowOf = (key: string): string => rowsOf({ in: key });
/** The policies, and what always needs a person. */
export const TRUST = "/v1/trust";
/** The kinds of pages, each with its look. */
export const KINDS = "/v1/kinds";
/** The views that this reader may read. */
export const VIEWS = "/v1/views";
/** What a person approved ahead of time. */
export const MANDATES = "/v1/mandates";
const aboutMandate = (what: string, key: string): string => `/v1/${what}?${new URLSearchParams({ mandate: key })}`;
export const mandateOf = (key: string): string => aboutMandate("mandate", key);
export const leftBy = (key: string): string => aboutMandate("left", key);
export const acceptedBy = (key: string): string => aboutMandate("accepted", key);
/** What it would have done. It writes nothing. */
export const triedOf = (says: unknown, days: number, at: string): string => `/v1/ask/mandate ${JSON.stringify({ says, days, at })}`;
/** What a person looks at first. */
export const TODAY = "/v1/today";
/** A day that is over, such as `2026-12-28`. */
export const ALIKE = "/v1/today/alike";
/** How many minutes the clock here is ahead of that of the server, which counts in UTC. */
export const minutesAhead = (now: Date): number => -now.getTimezoneOffset() || 0;
export const pastDay = (day: string, offset: number): string => `/v1/today/past?${new URLSearchParams({ day, offset: String(offset) })}`;
/** One part of the journal. `after` is where the part before it ends. */
export const journalOf = (by: string | null, after?: string | null, most = 50): string => `/v1/journal?${new URLSearchParams({ limit: String(most), ...(by && { by }), ...(after && { cursor: after }) })}`;
/** What a person pastes to start this agent. */
export const startOf = (agent: string): string => `/v1/start ${JSON.stringify({ agent })}`;
/** The windows of an agent that hold work or were heard lately. */
export const copiesOf = (agent: string): string => `/v1/agent/copies?${new URLSearchParams({ agent })}`;
/** One file of a page that is a folder. */
export const fileOf = (key: string, version: number, path: string, since?: number | null): string => `/v1/page/file?${new URLSearchParams({ key, version: String(version), path, ...(since && { since: String(since) }) })}`;
/** A part of a file for Excel, Word or PowerPoint, in words. */
export const lookedAt = (key: string, version: number, { path, since, sheet, from, at }: { path?: string | undefined; since?: number | null | undefined; sheet?: string | undefined; from?: number; at?: string | undefined }): string =>
  `/v1/page/look?${new URLSearchParams({ key, version: String(version), ...(since && { since: String(since) }), ...(path !== undefined && { path }), ...(sheet !== undefined && { sheet }), ...(from && { from: String(from) }), ...(at !== undefined && { at }) })}`;

/** The steps of a page, by where it stands or by what it is. */
export const stepsOf = (key: string): string => `/v1/page/steps?${new URLSearchParams({ key })}`;
export const stepsWith = (id: string): string => `/v1/page/steps?${new URLSearchParams({ id })}`;
/** What someone finds when they read the steps again. It writes nothing. */
export const triedSteps = (key: string): string => `/v1/do/steps.read ${JSON.stringify({ key, try: true })}`;
/** The steps as a work keeps them, at the version that it began with. */
export const keptSteps = allOf;
/** The pages that work can follow. */
export const FOLLOWABLE = "/v1/steps";
/** All work that follows this page, or that was made below it. */
export const runsOf = (page: string): string => `/v1/runs?${new URLSearchParams({ of: page })}`;
export const runOf = (run: string): string => `/v1/run?${new URLSearchParams({ run })}`;

/** The pages that approved plugins bring. */
export const BROUGHT = "/v1/bundle/pages";
/** The agents that a plugin runs. */
export const harnessOf = (bundle: string): string => `/v1/bundle/agents?${new URLSearchParams({ bundle })}`;
export const messagesOf = (agent: string): string => `/v1/messages?${new URLSearchParams({ agent })}`;
export const workOf = (agent: string): string => `/v1/work?${new URLSearchParams({ agent })}`;

const [PAGES, BELOW] = ["/pages", "/pages/"];
/** What a key can be made of. Whatever else stands in an address stays one word, so that it leads nowhere else. */
const KEY = /^[^/?#%.\\][^/?#%\\]*(\/[^/?#%.\\][^/?#%\\]*)*$/;
export const isKey = (words: string): boolean => KEY.test(words) && !/\s/.test(words);
/** The address of a place. A folder becomes a page with its first words, so both have the same one. */
export function folderAddress(place: string, query: readonly (readonly [string, string])[] = []): string {
  const asked = String(new URLSearchParams(query.map(([name, value]) => [name, value])));
  return BELOW + (KEY.test(place) ? place : encodeURIComponent(place)) + (asked && `?${asked}`);
}
export const placeIn = (path: string, query: URLSearchParams): string | null => (path.startsWith(BELOW) ? path.slice(BELOW.length) : path === PAGES ? query.get("in") : null) || null;

/** Where an address of before leads now, with all else that it says. */
export function newAddress(path: string, query: URLSearchParams, hash: string): string | undefined {
  const place = placeIn(path, query);
  if (path === PAGES && place) return folderAddress(place, [...query].filter(([name]) => name !== "in")) + hash;
  switch (path) {
    case "/":
      // The board of before could be narrowed. The tasks have the same names for it.
      return query.size ? `/tasks?${query}` : "/today";
    case "/trash":
    case "/plugins":
      return `/today?show=${path.slice(1)}`;
    case "/create-space":
      // The form is a dialog over Home now; the old address still leads to it.
      return "/home?create-space";
    case "/artifacts":
      return query.get("q") ? `${PAGES}?${new URLSearchParams({ find: query.get("q") ?? "" })}` : PAGES;
  }
  if (path.startsWith(OWN_TASKS)) return `/t/${path.slice(OWN_TASKS.length)}`;
  const thing = path.startsWith(THINGS) ? path.slice(THINGS.length) : "";
  return isMandate(thing) && !query.size ? mandateAddress(thing) + hash : undefined;
}
const THINGS = "/w/";
const OWN_TASKS = `${THINGS}sys/tasks/`;
/** One version of a page. */
export const versionAddress = (place: string, version: number): string => folderAddress(place, [["v", String(version)]]);
/** What a view shows on this page. `whole` asks for all its rows, and `for_all` asks for the one for all. */
export const viewOf = (asked: { view: string; on?: string; set?: Readonly<Record<string, string | number | boolean>>; whole?: boolean; draft?: boolean; for_all?: boolean; file?: boolean }): string => `/v1/ask/view ${JSON.stringify(asked)}`;
