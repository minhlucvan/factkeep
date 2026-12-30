import type { Face } from "../client/shapes.ts";
import { isPageSign, type PageSign, type SignName } from "../design/signs.tsx";
import { isColor, TONES, type Look, type Tone } from "../design/tile.tsx";
import { isMandate } from "./words.ts";

/** One of so many, and always the same one for the same words. */
function steady(words: string, many: number): number {
  const letters = [...words.normalize("NFKC").trim().toLowerCase()];
  const sum = letters.reduce((all, letter) => (all * 31 + (letter.codePointAt(0) ?? 0)) >>> 0, 7);
  return ((sum ^ (sum >>> 7)) >>> 0) % many;
}

/** One sign that a font has, such as an emoji. Letters are words, and words are no sign. */
const isOwnSign = (text: string): boolean =>
  text.length <= 16 && [...new Intl.Segmenter().segment(text)].length === 1 && /[\p{Extended_Pictographic}\p{Regional_Indicator}\p{S}]/u.test(text);

/** Pages were told to use these names before. */
const BEFORE = new Map<string, PageSign>([
  ["page", "doc"],
  ["day", "sun"],
  ["journal", "book"],
  ["table", "sheet"],
]);

/** The places that the app itself knows. All others have the sign that someone chose, or that of a folder. */
const KNOWN = new Map<string, Look>([
  ["handbook", { sign: "book", tone: "blue" }],
  ["agents", { sign: "agent", tone: "teal" }],
  ["people", { sign: "people", tone: "blue" }],
  ["policies", { sign: "shield", tone: "green" }],
  ["mandates", { sign: "seal", tone: "yellow" }],
  ["types", { sign: "data", tone: "teal" }],
  ["skills", { sign: "star", tone: "green" }],
  ["playbooks", { sign: "list", tone: "grey" }],
  ["plugins", { sign: "box", tone: "orange" }],
  ["tips", { sign: "bulb", tone: "yellow" }],
]);

/** What a page looks like: the sign and the colour that its fields `icon` and `color` name, or else those for what it is.
 * Such a colour goes by the name of the page, so it never changes. A place without a page is a folder. */
export function lookOf(key: string, page: { icon?: string; color?: string; table?: boolean } | null): Look {
  const known = KNOWN.get(key) ?? kindOf(key, page);
  const kind = page?.color !== undefined && isColor(page.color) ? { ...known, tone: page.color } : known;
  const own = page?.icon;
  if (own === undefined) return kind;
  if (isOwnSign(own)) return { ...kind, own };
  const sign = isPageSign(own) ? own : BEFORE.get(own);
  return sign ? { ...kind, sign } : kind;
}

function kindOf(key: string, page: { table?: boolean } | null): Look {
  if (isMandate(key)) return LOOKS.mandate;
  if (key.startsWith("policies/")) return LOOKS.policy;
  if (key.startsWith("agents/")) return { sign: "agent", tone: "teal" };
  if (key.startsWith("people/")) return { sign: "person", tone: "blue" };
  return { sign: !page ? "folder" : page.table ? "sheet" : "doc", tone: TONES[steady(key, TONES.length)] as Tone };
}

/** What an agent runs with. A plugin that this app does not know has the sign of a plugin and its own name. */
export type Program = { name: string; sign: SignName; tone: Tone };
export function programOf({ runs }: { runs?: string }): Program | undefined {
  if (runs === undefined) return undefined;
  return runs === "plugins/dsh" ? { name: "DeepSeek Harness", sign: "waves", tone: "blue" } : { name: runs.slice(runs.lastIndexOf("/") + 1), sign: "plug", tone: "orange" };
}

/** An agent looks like its program, until somebody chooses an icon. Then the program stands in the corner. */
export function lookOfAgent({ agent, look = {}, seat }: { agent: string; look?: Face; seat: { runs?: string } }): Look {
  const program = programOf(seat);
  const own = lookOf(agent, look);
  if (!program) return own;
  return look.icon === undefined ? { ...own, sign: program.sign, tone: look.color === undefined ? program.tone : own.tone } : { ...own, mark: program.sign };
}

/** How work can stand. The design gives each of these a colour. */
const STANDS = new Map<string, Tone>([["Running", "blue"], ["Waits for a person", "yellow"], ["Done", "green"], ["Stopped", "grey"]]);
/** The colour of a choice. It goes by its word, so it is the same in each folder. */
export const toneOf = (word: string): Tone => STANDS.get(word) ?? TONES[steady(word, TONES.length)] as Tone;

/** The places that are no page. */
export const LOOKS = {
  space: { sign: "home", tone: "teal" },
  today: { sign: "sun", tone: "yellow" },
  graph: { sign: "graph", tone: "teal" },
  people: { sign: "people", tone: "blue" },
  person: { sign: "person", tone: "blue" },
  agent: { sign: "agent", tone: "teal" },
  journal: { sign: "pen", tone: "orange" },
  tasks: { sign: "list", tone: "pink" },
  found: { sign: "find", tone: "grey" },
  tips: { sign: "bulb", tone: "yellow" },
  trust: { sign: "shield", tone: "green" },
  policy: { sign: "policy", tone: "green" },
  mandates: { sign: "seal", tone: "yellow" },
  mandate: { sign: "seal", tone: "yellow" },
  activity: { sign: "clock", tone: "grey" },
  logins: { sign: "key", tone: "grey" },
  skills: { sign: "bulb", tone: "yellow" },
  knowledge: { sign: "cap", tone: "blue" },
  drafts: { sign: "doc", tone: "grey" },
  plugin: { sign: "plug", tone: "orange" },
} as const satisfies Record<string, Look>;

/** What a result looks like: as its page says, or else by what it is. The key of a draft is only a number. */
export function lookOfResult(key: string, page: { icon?: string; color?: string; table?: boolean } = {}): Look {
  const { sign, own } = lookOf(key, page);
  const tone = page.color !== undefined && isColor(page.color) ? page.color : sign === "pic" ? "yellow" : sign === "sheet" ? "teal" : "grey";
  return { sign, tone, ...(own !== undefined && { own }) };
}
