import type { Block, Reviewed, Role } from "../../client/shapes.ts";
import { isFolder, ownThing } from "../journal/index.tsx";
import { isMandate, large, lastPart, many, nameOf, placeName, sentence } from "../words.ts";

/** A place in a file, as a search says it. The path is there if the page is a folder. */
export type Aim = { at: string; path?: string };

/** What an address asks for: a version, since which one it is compared, whether both stand beside each other, and whether
 * all that is stored is wanted. */
export type Asked = { version?: number; since?: number; isBeside: boolean; isStored: boolean; aim?: Aim };

export function askedOf(query: URLSearchParams): Asked {
  const number = (name: string) => (/^[1-9]\d{0,8}$/.test(query.get(name) ?? "") ? Number(query.get(name)) : undefined);
  const [version, since] = [number("v"), number("since")];
  const [at, path] = [query.get("at"), query.get("path")];
  return { ...(at && { aim: { at, ...(path && { path }) } }), ...(version && { version }), ...(since && { since }), isBeside: since !== undefined && query.get("side") === "1", isStored: query.get("stored") === "1" };
}

export const isHandbook = (key: string): boolean => /^agents\/[^/]+$/.test(key);
/** Where a tip stands among its neighbours, and nothing for what is none. */
export function tipsBeside(key: string): string | undefined {
  if (!/(^|\/)tips\/[^/]+$/.test(key)) return undefined;
  const scope = key.split("/").slice(0, -2).join("/");
  return scope ? `/tips?${new URLSearchParams({ scope })}` : "/tips";
}
export const isDraft = (key: string): boolean => key.startsWith("sys/drafts/");
const LONGEST = 120;

/** What a person calls it. A value has no title, and its first line says what it is. */
export function nameOfThing({ key, title, text, blocks }: Pick<Reviewed, "key" | "title" | "text" | "blocks">): string {
  if (isHandbook(key)) return `The handbook of ${nameOf(key)}`;
  const only = blocks?.[0];
  const [first = ""] = (text ?? (only && "text" in only && typeof only.text === "string" ? only.text : "")).trim().split("\n");
  if (title) return title;
  const own = ownThing(key);
  if (own) return large(own);
  // A tip has its title among its words, and those stand below.
  if (tipsBeside(key) !== undefined && first.startsWith("{")) return placeName(lastPart(key));
  return first ? ([...first].length > LONGEST ? `${[...first].slice(0, LONGEST).join("")}…` : first) : placeName(lastPart(key));
}

/** Whether a person can say yes or no here: to the newest version, which can be read, and that has no yes of another kind. A
 * draft goes to a place with its yes, and a mandate shows first what it would have done. */
export const mayDecide = ({ key, version, latest, gone, unreadable }: Reviewed, role: Role): boolean =>
  (role === "approve" || role === "manage") && version === latest && !gone && !unreadable && !isDraft(key) && !isMandate(key);

/** The files that come first, because they say what an agent is and what it may do. */
const FIRST = ["AGENTS.md", "agent.toml"];
export type FileAt = { path: string; change?: "new" | "changed" };

/** The files of a folder, as the server lists them in a table, each with what became of it. */
export function filesOf({ blocks }: Pick<Reviewed, "blocks">): { all: FileAt[]; gone: string[] } {
  const table = blocks?.[0];
  if (table?.shape !== "table") return { all: [], gone: [] };
  const { rows, cells = [], new_rows = [], gone_rows = [] } = table as Extract<Block, { shape: "table" }> & { cells?: [number, ...unknown[]][]; new_rows?: number[]; gone_rows?: string[][] };
  const [isNew, isChanged] = [new Set(new_rows), new Set(cells.map(([row]) => row))];
  const all = rows.map(([path = ""], at): FileAt => (isNew.has(at) ? { path, change: "new" } : isChanged.has(at) ? { path, change: "changed" } : { path }));
  const place = ({ path }: FileAt) => (FIRST.includes(path) ? FIRST.indexOf(path) : FIRST.length);
  return { all: all.toSorted((one, two) => place(one) - place(two)), gone: gone_rows.map(([path = ""]) => path) };
}

/** What comes in from a folder on a computer, what stays out, and who keeps it in step. */
export type FolderRule = {
  parts: { path: string; to: string; files: number }[];
  out?: { path: string; why: string }[];
  /** What the program itself holds back. It is not there in the rule of an older program. */
  held?: { why: string; count: number }[];
  /** Whether Office files come in too. Without it they stay in the folder. */
  office?: boolean;
  kept_by: string;
};
const PARTS = new Set(["parts", "out", "held", "office", "kept_by"]);
const OFFICE = "Excel, Word and PowerPoint files";
/** What a yes lets in beside text and pictures. The page of such a file never changes the file. */
export const officeSays = ({ office }: FolderRule): string | undefined => (office ? `${OFFICE} come in too. They go one way: a change here never reaches the file in the folder.` : undefined);

/** What it says that this app does not know. Nobody says yes to that without a word about it. */
export const strangeIn = (rule: FolderRule): string[] => Object.keys(rule).filter((name) => !PARTS.has(name));
export const partName = (path: string): string => (path === "." ? "The whole folder" : `“${path}”`);

/** The rule in what is stored, or nothing if it cannot be read in words. */
export function ruleIn(stored: unknown): FolderRule | undefined {
  const fact = stored as { fact?: { value?: { _folder?: FolderRule } }; value?: { _folder?: FolderRule } } | null;
  const rule = (fact?.fact ?? fact)?.value?._folder;
  return Array.isArray(rule?.parts) ? rule : undefined;
}

/** What a newer rule changes, each in a sentence. */
export function changesOf(was: FolderRule, now: FolderRule): string[] {
  const found: string[] = [];
  const by = <One extends { path: string }>(all: readonly One[] = []) => new Map(all.map((one) => [one.path, one]));
  const [parts, before] = [by(now.parts), by(was.parts)];
  for (const [path, { to, files }] of parts) {
    const old = before.get(path);
    if (!old) found.push(`${partName(path)} comes in too, to ${to}: ${many(files, "file")}`);
    if (old && old.to !== to) found.push(`${partName(path)} goes to ${to}, and not to ${old.to} any more`);
    if (old && old.files !== files) found.push(`${partName(path)} has ${many(files, "file")}, and had ${old.files.toLocaleString("en-GB")}`);
  }
  for (const path of before.keys()) if (!parts.has(path)) found.push(`${partName(path)} does not come in any more`);
  const [out, outBefore] = [by(now.out), by(was.out)];
  for (const [path, { why }] of out) {
    const old = outBefore.get(path);
    if (!old) found.push(`${partName(path)} stays out: ${why}`);
    else if (old.why !== why) found.push(`${partName(path)} still stays out, for another reason: ${why}`);
  }
  for (const path of outBefore.keys()) if (!out.has(path)) found.push(`${partName(path)} was named to stay out, and is not any more`);
  if (!was.office !== !now.office) found.push(now.office ? `${OFFICE} come in too` : `${OFFICE} do not come in any more`);
  if (was.kept_by !== now.kept_by) found.push(`${large(nameOf(now.kept_by))} keeps it in step, and not ${large(nameOf(was.kept_by))} any more`);
  if (JSON.stringify(was.held) !== JSON.stringify(now.held)) found.push("The program counted again what it holds back");
  const rest = (rule: FolderRule) => JSON.stringify(Object.entries(rule).filter(([name]) => !PARTS.has(name)).toSorted());
  if (rest(was) !== rest(now) || (!found.length && JSON.stringify(was) !== JSON.stringify(now))) found.push("Something changed that this page has no words for. Read how it is stored");
  return found;
}

const HELD: Record<string, readonly [one: string, more: string]> = {
  key: ["looks like a key or a login", "look like keys or logins"],
  hidden: ["has a name that begins with a dot", "have names that begin with a dot"],
  ignored: ["is ignored by Git", "are ignored by Git"],
  link: ["is a link", "are links"],
  too_large: ["is too large", "are too large"],
  no_text: ["is neither text nor a picture", "are neither text nor pictures"],
  bad_name: ["has a name that some computers do not allow", "have names that some computers do not allow"],
};
const OTHER = ["stays for another reason, such as a file that cannot be read", "stay for other reasons, such as files that cannot be read"] as const;
/** Why the program holds so many files back, for one and for more. */
export const heldSays = ({ why, count }: { why: string; count: number }): string => sentence(`${count.toLocaleString("en-GB")} ${((Object.hasOwn(HELD, why) && HELD[why]) || OTHER)[count === 1 ? 0 : 1]}`);

/** What is told below a file. Once all that changed is told in the file, nobody has to hear that it cannot be marked. If
 * more than the bytes differs, the warning stays. */
export const besideFile = (review: Reviewed, isTold: boolean): Reviewed => (isTold && review.file?.only_bytes ? { ...review, not_compared: null } : review);

/** The title stands above the text already. A first heading that says only the same is left out, and one with more in it, like
 * a link, stays. */
export function withoutTitle<One extends Partial<Pick<Reviewed, "blocks" | "title">>>(review: One): One {
  const { title } = review;
  const blocks = review.blocks ?? [];
  const at = blocks.findIndex(({ shape }) => shape === "heading");
  const first = blocks[at];
  // Its properties may stand above it, and nothing else.
  const isSame = at >= 0 && at < 2 && first?.shape === "heading" && !first.change && first.marks.length === 0 && first.text === title;
  return isSame ? { ...review, blocks: blocks.filter((_, place) => place !== at) } : review;
}

/** What a yes to it means. */
export function meansOf({ key, standing }: Pick<Reviewed, "key" | "standing">, rule?: FolderRule): string {
  if (isHandbook(key)) return "Yes means that this agent can come in, and that it works by these words. When its folder changes, the new version needs its own yes.";
  if (isFolder(key) && rule) {
    const files = rule.parts.reduce((sum, one) => sum + one.files, 0);
    return `Yes means that ${files === 1 ? "this file comes" : `these ${files.toLocaleString("en-GB")} files come`} in and stay in step with the folder on that computer, in both directions. ${rule.office ? "Office files go one way. " : ""}Before your yes, nothing of this version moves.`;
  }
  if (standing === "accepted") return "A mandate accepted it already. After your yes it stands on the word of a person.";
  return "People and agents can rely on it after your yes.";
}

type Wrote = { version: number; wrote?: readonly (readonly [what: string, who: string])[] };
const versionsOf = ({ versions }: Pick<Reviewed, "versions">): Wrote[] => (Array.isArray(versions) ? (versions as Wrote[]) : []);
const isBy = (me: string, { wrote = [] }: Wrote): boolean => wrote.some(([what, who]) => what === "person" && who === me) && !wrote.some(([what]) => what === "agent");
/** Whether this person wrote the newest version themself, and no agent for them. */
export function isMine(review: Pick<Reviewed, "versions">, me: string): boolean {
  const newest = versionsOf(review).toSorted((one, other) => other.version - one.version)[0];
  return newest !== undefined && isBy(me, newest);
}

/** How a file stands that this person put in, in the words of every page. What somebody else or an agent made has none: that
 * waits for a yes. */
export function ownLine(review: Pick<Reviewed, "standing" | "before" | "decision" | "versions">, me: string): string | undefined {
  const { standing, before, decision } = review;
  if (standing !== "waiting" || !isMine(review, me)) return undefined;
  if (before !== null) return decision?.by === me ? "Changed after your yes" : undefined;
  return versionsOf(review).every((one) => isBy(me, one)) ? "Draft, only you wrote here" : "Nobody has approved it yet";
}

/** The new name of a file, which keeps its ending: without that no computer knows how to open it. Nothing if it is no new one. */
export function fileNamed(words: string, was: string): string | undefined {
  const name = words.trim();
  const end = /\.[a-z0-9]{1,8}$/i.exec(was)?.[0] ?? "";
  if (!name || name === was) return undefined;
  const whole = name.toLowerCase().endsWith(end.toLowerCase()) ? name : name + end;
  return whole === was ? undefined : whole;
}
