export { Agent } from "./agent.tsx";
export { NewAgent } from "./new-agent.tsx";
export { Brought } from "./brought.tsx";
// What another part of the app may use: the one-click dialogs, the words of With, and the folder of a new agent.
export { KeyDialog, KeyBody, GET_KEY } from "./key-dialog.tsx";
export { PromptDialog, PromptBody, copyPrompt, type PromptShown } from "./prompt-dialog.tsx";
export { WITH, NO_DESKTOP, withOf, withOfList, withOfProgram, overviewNotes, oneClickOf, type WithId, type OneClick, type Action as OneClickAction, type ActionKind as OneClickKind } from "./one-click.ts";
export { PRESETS, WITH_CHOICES, programOfWith, keyOf, filesOf, type Draft } from "./new.ts";
