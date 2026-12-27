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
export const journalOf = (by: string | null, after?: string | null): string => `/v1/journal?${new URLSearchParams({ limit: "50", ...(by && { by }), ...(after && { cursor: after }) })}`;
