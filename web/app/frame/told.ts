import type { Versions } from "../../client/shapes.ts";
import { lastPart, nameOf } from "../words.ts";

type Version = Pick<Versions["versions"][number], "from" | "by" | "folder">;

/** How the list of versions tells one of them. Nobody knows who changed a file on a computer. So a version from a folder
 * says whose program brought it, and names nobody as its writer. */
export function toldOf({ from, by, folder }: Version): { what: string; folder?: string; beside: string } {
  const who = by.agent ?? by.person;
  if (folder === undefined) return { what: `${nameOf(who ?? "someone")} ${from === 1 ? "made" : "changed"} the page`, beside: "" };
  return { what: from === 1 ? "Came from the folder" : "Changed in the folder", folder: lastPart(folder), beside: who ? `brought by the program of ${nameOf(who)}` : "" };
}
