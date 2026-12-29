import { folderName, isFolder } from "./folders.ts";

const NAMES: Record<string, string> = { steps: "the steps of a page", drafts: "a draft", reviews: "a decision", runs: "a work", sources: "a source", suggestions: "a suggestion", mandates: "what a mandate did", access: "who may do what", agents: "an agent", tasks: "a task" };
/** What people call a thing that the program keeps for itself. Its address says nothing to anybody. */
export function ownThing(key: string): string | undefined {
  if (!key.startsWith("sys/")) return undefined;
  return isFolder(key) ? folderName(key) : (NAMES[key.split("/")[1] ?? ""] ?? "something that the program keeps for itself");
}
