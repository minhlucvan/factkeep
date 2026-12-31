import type { ScriptKind, ScriptTrustShown, TrustFor, TrustSet, ViewRead } from "../../client/shapes.ts";
import { large, manyOf, nameInWords, nameOf } from "../words.ts";

/** What the server answers about the scripts of one version, and whether this is a view of a past day. */
export const trustQuestion = (key: string, version: number, asOf = false): string =>
  `/v1/trust/script?${new URLSearchParams({ key, version: String(version), ...(asOf && { as_of: "true" }) })}`;

/** Gives or takes back trust in the scripts of one exact version. */
export const trustSet = (key: string, version: number, audience: TrustFor, trusted: boolean): TrustSet => ({ key, version, for: audience, trusted });

/** Who wrote it, for the middle of a sentence. */
export const makerName = (madeBy: string | undefined, me?: string): string =>
  madeBy === undefined ? "somebody" : madeBy === me ? "you" : nameOf(madeBy);

/** The same at the beginning of a sentence. */
export const makerStart = (madeBy: string | undefined, me?: string): string => large(makerName(madeBy, me));

const and = (all: readonly string[]): string =>
  all.length < 2 ? (all[0] ?? "") : all.length === 2 ? `${all[0]} and ${all[1]}` : `${all.slice(0, -1).join(", ")} and ${all.at(-1)}`;

const fieldName = (field: string): string => (field === "title" ? "the title" : nameInWords(field));

const readSaid = (read: ViewRead, name: string): string => {
  const list = and((read.fields ?? []).map(fieldName));
  const kind = read.kind === undefined ? undefined : manyOf(nameInWords(read.kind));
  const source =
    kind !== undefined
      ? `of all ${kind}`
      : read.below !== undefined
        ? `below ${read.below}`
        : read.read !== undefined
          ? `of the read ${read.read}`
          : read.from !== undefined
            ? `from ${read.from}`
            : undefined;
  if (list && source) return `${list} ${source}`;
  if (list) return list;
  if (source) return source;
  return nameInWords(name);
};

/** What a view reads, as the question says it. */
export const readsSaid = (reads: Record<string, ViewRead> | undefined): string => {
  const all = Object.entries(reads ?? {});
  if (!all.length) return "It reads nothing from the space.";
  return `It reads ${all.map(([name, read]) => readSaid(read, name)).join("; ")}, as far as you may read them.`;
};

/** Where its scripts may call or load, and send what they read. `anywhere` is named as such. */
export const reachSaid = (mayReach: readonly string[]): string => {
  const anywhere = mayReach.includes("anywhere");
  const list = and(mayReach.filter((one) => one !== "anywhere"));
  if (anywhere && list) return `It may call or load anywhere and ${list}. It can send what it reads to anyone.`;
  if (anywhere) return "It may call or load anywhere. It can send what it reads to anyone.";
  if (list) return `It may call or load ${list}. What it reads could be sent there.`;
  return "It may call or load no other address.";
};

/** What a person reads before they run the scripts of one version. */
export const questionLines = (
  state: Pick<ScriptTrustShown, "made_by" | "reads" | "may_reach">,
  me?: string,
): string[] => [
  `It holds scripts that ${makerName(state.made_by, me)} wrote. Factkeep has not checked what they do.`,
  readsSaid(state.reads),
  reachSaid(state.may_reach),
  "It can send what it reads by making this frame go to another address; browsers do not stop that.",
  "It cannot get your login, or any other page.",
  "It can look like something else, such as a login. Never type a password in it.",
];

/** Who trusted this version, and for whom. */
export const trustLines = (
  state: Pick<ScriptTrustShown, "everybody" | "mine" | "mine_for_everybody">,
  me?: string,
): string[] => {
  const lines: string[] = [];
  const everybodyByMe = state.everybody?.by === me;
  if (state.everybody) {
    lines.push(
      everybodyByMe
        ? "You trusted this for everybody."
        : `${large(nameOf(state.everybody.by))} trusted this for everybody.`,
    );
  }
  if (state.mine_for_everybody && !everybodyByMe) lines.push("You trusted this for everybody.");
  else if (state.mine && !state.mine_for_everybody) lines.push("You trusted this.");
  return lines;
};

/** What the line above the frame says about its scripts. */
export const lineStatus = (state: Pick<ScriptTrustShown, "runs" | "scripts_off">, stopped: boolean): string => {
  if (state.scripts_off) return "Scripts are switched off here.";
  if (!state.runs) return "Its scripts are off.";
  return stopped ? "Its scripts are stopped." : "Its scripts run.";
};

/** A view of a past day runs scripts only for the person who trusted that version. */
export const pastNote = (state: Pick<ScriptTrustShown, "runs">, past: boolean): string | undefined =>
  past && !state.runs ? "In a view of a past day, scripts run only if you trusted this version yourself." : undefined;

/** Whether there are rows to show as a table. */
export const hasReads = (state: Pick<ScriptTrustShown, "reads"> | undefined): boolean => Object.keys(state?.reads ?? {}).length > 0;

/** The frame's sandbox. It gets scripts only while it runs, and never the app's origin. */
export const frameSandbox = (runs: boolean, stopped: boolean): string => (runs && !stopped ? "allow-scripts" : "");

/** Whether the frame is stopped after trust changed. A frame that lost its trust stays stopped until it runs again. */
export const stoppedAfter = (wasRunning: boolean, runs: boolean, stopped: boolean): boolean => {
  if (runs && !wasRunning) return false;
  if (!runs && wasRunning) return true;
  return stopped;
};

/** The kind in words, for a sentence. */
export const kindWord = (kind: ScriptKind): string => kind;
