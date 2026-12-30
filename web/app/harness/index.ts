// The agents that plugins run, for what stands on every page. Their own pages are in `agents`, and come later.
export { pageAddressOf, useAskingAgain, useHarnessed, useJob, type BroughtPage } from "./harnessed.ts";
export { isItsPage, placeAddress, PAGES, shownAt, skillAddress, TABS, type PageId, type TabId } from "./places.ts";
export { skillsIn, useFolder, versionOf, type SkillFile } from "./skills.ts";
export { ItsHandbook } from "./own-pages.tsx";
export { SideAgents } from "./side.tsx";
export { StoppedThemselves } from "./stopped.tsx";
export { inboxOf, isHalted, isOff, limitsOf, notYet, outboxOf, standOf, tokensOf, unreadIn, whyStopped, type Harnessed, type Received, type Stand } from "./talk.ts";
