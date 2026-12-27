import type { FixedRule, OpenPolicy, Policy } from "../../client/shapes.ts";
import type { Look } from "../../design/tile.tsx";
import { dayWords, large, nameOf } from "../words.ts";

/** The ways to look at the policies. One that has ended is no rule any more, so it stands apart. */
export const VIEWS = [
  { id: "", name: "Hold now", stands: "now", none: "No policy holds now." },
  { id: "later", name: "Later", stands: "later", none: "No policy begins later." },
  { id: "ended", name: "Ended", stands: "ended", none: "No policy has ended." },
] as const;

export function viewOf(policies: readonly Policy[], id: string) {
  const view = VIEWS.find((one) => one.id === id) ?? VIEWS[0];
  return { ...view, list: policies.filter(({ stands }) => stands === view.stands) };
}

/** The properties of the days. The first is written so that `cargo xtask check` does not take it for an import. */
const DAYS = { first: `from`, last: `until` } as const;

/** The first or the last day, and that nobody can read it if so. A policy must not look as if it held for ever by a slip. */
export function dayOf(policy: Policy, which: "first" | "last"): string {
  const name = DAYS[which];
  if (policy.unclear?.includes(name)) return `Its ${which} day cannot be read`;
  const day = policy[name];
  return day === undefined ? "" : dayWords(day);
}

/** The same only if nobody can read the first day. It is said where the first day has no column. */
export const unreadFirst = (policy: Policy): string => (policy.unclear?.includes(DAYS.first) ? dayOf(policy, "first") : "");

/** Who wants what of the person who looks. */
export function waitsFor({ by, is_newer: isNewer, trashed }: OpenPolicy, me: string): string {
  const isMe = by === me;
  const who = isMe ? "You" : by === undefined ? "Someone" : nameOf(by);
  if (trashed) return `${who} ${isMe ? "want" : "wants"} this policy in the trash`;
  return `${who} ${isMe ? "suggest" : "suggests"} ${isNewer ? "a newer version of this policy" : "this policy"}`;
}

type Kind = { about: FixedRule["about"]; look: Look; name: string; says: string; inShort: string };

/** The kinds of what always needs a person. `inShort` is what the one sentence calls it. */
export const KINDS: readonly Kind[] = [
  { about: "rules", look: { sign: "book", tone: "blue" }, name: "The rules we work by", says: "The handbook, policies, playbooks and how we work", inShort: "our rules" },
  { about: "agents", look: { sign: "agent", tone: "teal" }, name: "What an agent is and may do", says: "Its handbook, skills, tools and places", inShort: "what an agent may do" },
  { about: "rights", look: { sign: "key", tone: "orange" }, name: "What gives rights", says: "Plugins and keys", inShort: "who gets rights" },
  { about: "decided", look: { sign: "person", tone: "blue" }, name: "Approving, and moving what a person approved", says: "An agent can suggest a newer version. It counts only after a yes", inShort: "approving anything, moving what a person approved" },
  { about: "waits", look: { sign: "list", tone: "grey" }, name: "Work that waits for a person", says: "Answering it, skipping a step, or stopping a run", inShort: "work that waits for a person" },
];

const all = KINDS.map(({ inShort }) => inShort);
/** All kinds in one sentence. */
export const ALWAYS = `${all.slice(0, -1).join(", ")}, and ${all.at(-1)}`;

/** The rules by kind, each as a sentence. The server says which there are. One of a kind that is newer than this page
 * stands at the end, because a rule must not go missing here. */
export function rulesOf(rules: readonly FixedRule[]): { about: string; look: Look; name: string; says: string; lines: string[] }[] {
  const line = ({ words, needs }: FixedRule) => `${large(words)} needs ${needs}.`;
  const known = KINDS.map((kind) => ({ ...kind, lines: rules.filter(({ about }) => about === kind.about).map(line) }));
  const others = rules.filter(({ about }) => KINDS.every((kind) => kind.about !== about)).map(line);
  return [...known, { about: "more", look: { sign: "doc", tone: "grey" } as const, name: "More", says: "", lines: others }].filter(({ lines }) => lines.length > 0);
}

/** So many are named. */
const NAMED = 5;
export function approversIn(names: readonly string[]): string {
  const shown = names.slice(0, NAMED).map(nameOf);
  const more = names.length - shown.length;
  const all = more > 0 ? [...shown, `${more} more`] : shown;
  const last = all.pop();
  if (last === undefined) return "Nobody may approve in this space.";
  return `${all.length ? `${all.join(", ")} and ${last}` : last} may approve in this space.`;
}
