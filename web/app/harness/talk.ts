import type { HarnessAgents, MessageLine, Messages, Uses } from "../../client/shapes.ts";
import { isSilent } from "../coming.ts";
import { large, many, nameOf, sentence } from "../words.ts";

export type Harnessed = HarnessAgents["agents"][number];
/** `stopping` and `closing` were told to stop or to be off, and their runner did not say yet that it is done. */
type Is = "work" | "ready" | "stopping" | "closing" | "stopped" | "itself" | "off" | "away" | "never";
export type Stand = { is: Is; words: string };
/** How a window stands that reads the messages itself. `closed` was not heard for long, or never. */
export type Reader = Stand | { is: "open" | "closed"; words: string };

/** Whether a runner told something of this agent not long ago. A runner that waits does so at least every two minutes. That
 * the login of the agent was used proves nothing: `factkeep runner check` uses it too. */
const isOn = ({ told_at }: Harnessed["work"], now: number): boolean => told_at !== undefined && !isSilent(told_at, now);

/** How an agent stands that a plugin runs. What a person said to it counts more than what its computer tells. */
export function standOf({ agent, halted, heard_at, work }: Harnessed, me: string, now: number): Stand {
  // Until its runner says that all of it is gone, it may still work.
  if (halted && !halted.arrived) return { is: halted.off ? "closing" : "stopping", words: "Has not stopped yet" };
  if (halted?.off) return { is: "off", words: "Turned off" };
  if (halted?.by === agent) return { is: "itself", words: "Stopped by itself" };
  if (halted) return { is: "stopped", words: `Stopped by ${halted.by === me ? "you" : nameOf(halted.by)}` };
  if (!heard_at) return { is: "never", words: "No computer runs it yet" };
  if (!isOn(work, now)) return { is: "away", words: "Its computer is off" };
  if (work.runs) return { is: "work", words: "At work" };
  return isSpent(work.uses) || work.uses?.failing ? { is: "itself", words: "Stopped by itself" } : { is: "ready", words: "Ready" };
}
const isSpent = (uses: Uses | undefined): boolean => uses !== undefined && (uses.spent === true || uses.tokens >= uses.tokens_per_day);

/** Why an agent stopped by itself, or nothing if it did not. */
export function whyStopped(line: Harnessed, now: number): string | undefined {
  if (standOf(line, "", now).is !== "itself") return undefined;
  if (line.halted) return sentence(line.halted.why || "it did not say why");
  return line.work.uses?.failing ? "Its model failed too often today, so it goes on tomorrow. Failed calls are not in the tokens here, and may still cost money." : "It used its tokens of today, and goes on tomorrow.";
}
/** What is known of an agent that was told to stop and did not confirm it. A computer that is silent proves nothing. */
export const notYet = ({ halted, work }: Harnessed, now: number): string | undefined =>
  !halted || halted.arrived ? undefined : isOn(work, now) ? "It is ending all that it started" : "Its computer does not answer, so it may still work";
/** Whether only somebody at its computer lets it work again. */
export const isOff = ({ is }: Reader): boolean => is === "off" || is === "closing";
export const isHalted = ({ is }: Reader): boolean => is === "stopped" || is === "itself" || is === "off";

const short = (count: number): string => {
  const [size, sign] = count >= 1e6 ? [1e6, " M"] : count >= 10_000 ? [1000, " k"] : [1, ""];
  return `${(count / size).toLocaleString("en-GB", { maximumFractionDigits: 1 })}${sign}`;
};
/** The tokens of today beside their limit. Until its computer told them, nobody knows them. */
export const tokensOf = (uses: Uses | undefined): { words: string; part: number | undefined; isSpent: boolean } =>
  uses
    ? { words: `${short(uses.tokens)} of ${short(uses.tokens_per_day)}`, part: Math.min(100, Math.round((uses.tokens / Math.max(1, uses.tokens_per_day)) * 100)), isSpent: isSpent(uses) }
    : { words: "Not known yet", part: undefined, isSpent: false };

const size = (mb: number): string => (mb >= 1024 ? `${(mb / 1024).toLocaleString("en-GB", { maximumFractionDigits: 1 })} GB` : `${mb} MB`);
const count = (all: number): string => (all >= 1e6 && all % 100_000 === 0 ? `${all / 1e6} million` : all.toLocaleString("en-GB"));
export function limitsOf({ tokens_per_day, minutes, starts_per_day, memory_mb, disk_mb, hosts = [] }: Uses): { name: string; value: string }[] {
  return [
    { name: "Tokens in a day", value: count(tokens_per_day) },
    { name: "Time for one task", value: minutes % 60 ? many(minutes, "minute") : many(minutes / 60, "hour") },
    { name: "Starts in a day", value: count(starts_per_day) },
    { name: "Memory", value: size(memory_mb) },
    { name: "Size of its folder", value: size(disk_mb) },
    { name: "May reach on the network", value: hosts.length ? `Factkeep, its model, ${hosts.join(", ")}` : "Only Factkeep and its model" },
  ];
}

/** `did` is an order that was done, and `answered` are words with an answer. */
type How = "waits" | "reads" | "answered" | "did" | "lost";
export type Received = { key: string; by: string; at: string; text: string | undefined; order: string | undefined; isNow: boolean; stands: How; since: string | undefined; why: string | undefined };
export type Sent = { key: string; at: string; text: string; to: { by: string; text: string } | undefined; isStop: boolean };

/** Until the agent did it, a stop was only told. */
const orderIn = ({ says, state }: MessageLine): string | undefined => ("words" in says ? undefined : "stop" in says ? ("done" in state ? "stopped it" : "told it to stop") : "go_on" in says ? "let it go on" : "off" in says ? ("done" in state ? "turned it off" : "told it to turn off") : "turned it on");
const wordsIn = ({ says }: MessageLine): string | undefined => ("words" in says ? says.words.text : undefined);

/** What people wrote or ordered, with what became of each. */
export const inboxOf = (all: Messages["messages"], agent: string): Received[] =>
  all.filter(({ by }) => by !== agent).map((one) => {
    const { key, by, at, says, state } = one;
    const text = wordsIn(one);
    const stands: How = "waits" in state ? "waits" : "given" in state ? "reads" : "lost" in state ? "lost" : text === undefined ? "did" : "answered";
    const since = "given" in state ? state.given.at : "done" in state ? state.done.at : "lost" in state ? state.lost.at : undefined;
    return { key, by, at, text, order: orderIn(one), isNow: "words" in says && says.words.now === true, stands, since, why: "lost" in state ? state.lost.why : undefined };
  });

/** What the agent wrote: each answer with the message that it is for, and why it stopped by itself. */
export const outboxOf = (all: Messages["messages"], agent: string): Sent[] =>
  all.flatMap((one): Sent[] => {
    const { key, by, at, says, state } = one;
    if (by === agent) {
      const why = "stop" in says ? says.stop.why : undefined;
      return [{ key, at, text: why || `${large(orderIn(one) ?? "wrote").replace(" it", "")} at its computer`, to: undefined, isStop: true }];
    }
    const text = wordsIn(one);
    return text !== undefined && "done" in state && state.done.text ? [{ key, at: state.done.at, text: state.done.text, to: { by, text }, isStop: false }] : [];
  });

/** So many messages of people the agent has not read yet. */
export const unreadIn = (all: Messages["messages"], agent: string): number => inboxOf(all, agent).filter(({ stands, text }) => stands === "waits" && text !== undefined).length;
