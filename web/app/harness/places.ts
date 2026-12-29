import { LOOKS } from "../looks.ts";

/** What lies in the folder of an agent. The folder itself has the handbook as its text. */
export const PLACES = [
  { id: "space", name: "Space", look: LOOKS.agent },
  { id: "tasks", name: "Tasks", look: LOOKS.tasks },
  { id: "skills", name: "Skills", look: LOOKS.skills },
  { id: "knowledge", name: "Knowledge", look: LOOKS.knowledge },
  { id: "drafts", name: "Drafts", look: LOOKS.drafts },
  { id: "journal", name: "Journal", look: LOOKS.journal },
] as const;
export type PlaceId = (typeof PLACES)[number]["id"];
export const isPlace = (word: string | null): word is PlaceId => PLACES.some(({ id }) => id === word);

/** What one reads about an agent on its own page. */
export const TABS = [
  { id: "inbox", name: "Inbox" },
  { id: "outbox", name: "Outbox" },
  { id: "overview", name: "Overview" },
  { id: "starts", name: "When it starts" },
  { id: "rights", name: "Rights" },
] as const;
export type TabId = (typeof TABS)[number]["id"];

export const placeAddress = (agent: string, at: PlaceId | TabId, more: Readonly<Record<string, string>> = {}): string => (at === "inbox" ? `/${agent}` : `/${agent}?${new URLSearchParams({ at, ...more })}`);
