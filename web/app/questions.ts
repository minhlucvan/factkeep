/** Questions that several parts ask, written once: whoever changes something says which of them is old. */
export const MEMBERS = "/v1/members {}";
export const AGENTS = "/v1/team/agents {}";
export const AT_WORK = "/api/agents";
export const BEGINNING = "/v1/team/beginning {}";
export const SPACES = "/v1/spaces";
export const FAVOURITES = "/api/favourites";
export const placesIn = (place: string, after = ""): string => `/api/pages?${new URLSearchParams({ in: place, after })}`;
export const foundBy = (words: string): string => `/api/pages/find?${new URLSearchParams({ words })}`;
/** What a person looks at first. */
export const TODAY = "/v1/today";
/** One part of the journal. `after` is where the part before it ends. */
export const journalOf = (by: string | null, after?: string | null, most = 50): string => `/v1/journal?${new URLSearchParams({ limit: String(most), ...(by && { by }), ...(after && { cursor: after }) })}`;
/** What a person pastes to start this agent. */
export const startOf = (agent: string): string => `/v1/start ${JSON.stringify({ agent })}`;
/** One file of a page that is a folder. */
export const fileOf = (key: string, version: number, path: string): string => `/v1/page/file?${new URLSearchParams({ key, version: String(version), path })}`;
