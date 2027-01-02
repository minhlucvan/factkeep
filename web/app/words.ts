import type { KindProperty, Role, TaskLine, WorkedValue } from "../client/shapes.ts";
import { Refusal } from "../client/wire.ts";
import { UNTITLED } from "../design/title.tsx";

const AGENTS = "agents/";
const PERSONS = "people/";

/** What a role is called here. */
export const MAY: Record<Role, string> = { read: "sees", work: "writes", approve: "says yes", manage: "looks after it" };

/** The same words with a capital first. */
export const large = (words: string): string => words.slice(0, 1).toUpperCase() + words.slice(1);

/** One part of a name for programs: `how-we-work` is "How we work", and a day such as `2026-02-06` stays one. */
const part = (name: string): string => large(/--|-$/.test(name) ? name : name.replace(/(?<!\d)-|-(?!\d)/g, " "));

/** The name of a property, as it stands in a file, in words. */
export const nameInWords = (name: string): string => part(name.replace(/(?<=\p{L})_(?=[\p{L}\p{N}])|(?<=\p{N})_(?=\p{L})/gu, " "));

/** What the page calls a property. One that nobody named has the word of the file. */
export const calledAs = (name: string, called = name): string => (called === name ? nameInWords(name) : called);

export const isAgent = (name: string): boolean => name.startsWith(AGENTS);

/** What people call someone. Names for programs have no capitals and no spaces, so two that differ never look the same. */
export function nameOf(name: string): string {
  if (isAgent(name)) return name.slice(AGENTS.length);
  // We say "you" to the reader, so nobody else is called so.
  if (!name.startsWith(PERSONS) || name === `${PERSONS}you`) return name;
  // A person with two names has two capitals.
  return name.slice(PERSONS.length).split("/").map((one) => part(one).split(" ").map(large).join(" ")).join(" / ");
}

/** What the reader sees for their own name: the first person stands as “You” until they set a name in Settings. */
export const ownName = (me: string): string => (me === `${PERSONS}you` ? "You" : nameOf(me));

export const lastPart = (key: string): string => key.slice(key.lastIndexOf("/") + 1);
export const parents = (key: string): string[] =>
  key
    .split("/")
    .slice(0, -1)
    .map((_, at, parts) => parts.slice(0, at + 1).join("/"));

/** A place without a page: as its folder is called outside, or else in the words of its name. */
/** What stands in place of a part of a page that leads to nothing. It does not say which of the two it is. */
export const GONE = "What stood here is gone, or you may not see it.";

export function placeName(key: string, written?: string | null): string {
  if (!written) return part(lastPart(key));
  const [first = ""] = written.split(/\s/);
  return first === first.toLowerCase() ? large(written) : written;
}

const WRITTEN = /(?<!!)\[\[([^[\]|\n]+)(?:\|([^[\]\n]+))?\]\]/g;
/** The words with each link that is written as `[[key|words]]` told by the title of its page. If its own words say
 * something else, the title stands behind them: a yes covers where it leads. */
export const withTitles = (words: string, titles: Readonly<Record<string, string>>): string =>
  words.replace(WRITTEN, (_, key: string, own?: string) => {
    const title = Object.hasOwn(titles, key) ? titles[key]! : placeName(key);
    return !own || own.trim() === title ? title : `${own.trim()} (${title})`;
  });

/** What people call a mandate: its title, as somebody wrote it. Without one it has the words of its name. */
export const mandateName = (key: string, title?: string): string => title || placeName(lastPart(key));
/** A kind of pages. What lies deeper belongs to one, such as the text with which a new page begins. */
export const isKind = (key: string): boolean => /^types\/[^/]+$/.test(key);
/** A view. What lies deeper is a page like any other. */
export const isView = (key: string): boolean => /^views\/[^/]+$/.test(key);
/** What to call it before its title is here. */
export const viewName = (key: string): string => placeName(lastPart(key));
/** Whether a mandate stands there: at the top of the space, or with the pages that it is about. */
export const isMandate = (key: string): boolean => /^(?!sys\/)(.+\/)?mandates\/./.test(key);
/** `/trust/tea-prices`, or `/trust/shop/mandates/tea-prices` for one that a page has for itself. */
export const mandateAddress = (key: string): string => `/trust/${key.replace(/^mandates\//, "")}`;
/** Where a person sets an agent up, or goes for one part of it. */
export const setupAddress = (agent: string, part: "" | "read" | "window" = ""): string => `/${agent}?setup${part && `=${part}`}`;
/** The mandate at such an address. */
export const mandateAt = (name: string): string => (isMandate(name) ? name : `mandates/${name}`);

/** The longest name that is still easy to read in an address. */
const LONGEST = 60;
/** The name of a page in its address, from its title. A title without such letters has none, and its page is a `page`. */
export function nameFrom(title: string): string {
  const letters = title.toLowerCase().replaceAll("đ", "d").replaceAll("ß", "ss").normalize("NFKD").replace(/\p{M}/gu, "");
  const name = letters.replace(/[^a-z0-9]+/g, "-").slice(0, LONGEST).replace(/^-+|-+$/g, "");
  return name || "page";
}

/** Some letters by chance, for a name that nobody has. */
export const letters = (many: number): string => [...crypto.getRandomValues(new Uint8Array(many))].map((byte) => (byte % 36).toString(36)).join("");

/** The whole way to a place, for where two of them end the same. */
export const wayName = (key: string): string => [...parents(key), key].map((one) => placeName(one)).join(" / ");

/** What each of these is called. Where two would look the same, each says the end of its key too. */
export function namesIn(all: readonly { key: string; page: { title: string } | null; written: string | null }[]): (key: string) => string {
  const looks = (name: string) => name.normalize("NFKC").replace(/\s+/g, " ").trim().toLowerCase();
  const names = new Map(all.map(({ key, page, written }) => [key, page ? (page.title.trim() ? page.title : UNTITLED) : placeName(key, written)]));
  const seen = new Map<string, number>();
  for (const name of names.values()) seen.set(looks(name), (seen.get(looks(name)) ?? 0) + 1);
  return (key) => {
    const name = names.get(key) ?? placeName(key);
    return (seen.get(looks(name)) ?? 0) > 1 ? `${name} (${lastPart(key)})` : name;
  };
}

export const many = (count: number, one: string, more = `${one}s`): string => `${count.toLocaleString("en-GB")} ${count === 1 ? one : more}`;

export const sentence = (text: string): string => large(text) + (/[.!?]$/.test(text) ? "" : ".");
/** What fits, for a person: they pick a page or somebody by the name, and never type a key. */
export const plainly = (fits: string): string => fits.replace(/ is a link to a page, such as \[\[[^\]]*\]\]/, " is a page: choose one from the list").replace(/( is a person or an agent), such as (?:people|agents)\/[^\s.]+/, "$1: choose one from the list");
/** Why something did not work, for people. A value that does not fit is told without the address of its page. */
export const whyOf = (error: unknown): string => (error instanceof Refusal && error.fits.length ? error.fits.map((one) => sentence(plainly(one))).join(" ") : isUnknown(error) ? "This server cannot do that yet." : sentence(error instanceof Error ? error.message : "this did not work"));
/** Whether the server does not know this part of the app yet. Then the part is not there, and nobody reads why. */
export const isUnknown = (why: unknown): boolean => why instanceof Refusal && why.isUnknown;

const [MINUTE, HOUR, DAY] = [60_000, 3_600_000, 86_400_000];
const hours = new Intl.DateTimeFormat("en-GB", { timeStyle: "short" });
const dayOfYear = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short" });
const dayOfAny = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric" });
const whole = new Intl.DateTimeFormat("en-GB", { dateStyle: "medium", timeStyle: "short" });

const dayAlone = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
/** A day such as `2026-02-06`. It is the same day everywhere. */
export const dayWords = (day: string): string => dayAlone.format(new Date(day));

const dayInFull = new Intl.DateTimeFormat("en-GB", { dateStyle: "long", timeZone: "UTC" });
/** The same day in a sentence, such as "1 March 2027". */
export const longDay = (day: string): string => dayInFull.format(new Date(day));

export const wholeTime = (at: number): string => whole.format(at);

/** The same, and after a day the number of days, as Today says it. */
export function daysAgo(at: number, now: number): string {
  const passed = Math.floor((now - at) / DAY);
  if (!(passed >= 1)) return ago(at, now);
  if (passed === 1) return "yesterday";
  return passed < 60 ? `${passed} days ago` : `${Math.round(passed / 30)} months ago`;
}

/** When something was done, as people say it. */
export function ago(at: number, now: number): string {
  const passed = now - at;
  // Two clocks never agree quite. What is further ahead is no past.
  if (!(passed > -2 * MINUTE)) return wholeTime(at);
  if (passed < MINUTE) return "just now";
  if (passed < HOUR) return `${Math.floor(passed / MINUTE)} min ago`;
  if (passed < DAY) return `${Math.floor(passed / HOUR)} h ago`;
  const before = new Date(now);
  before.setDate(before.getDate() - 1);
  if (new Date(at).toDateString() === before.toDateString()) return `yesterday, ${hours.format(at)}`;
  return (new Date(at).getFullYear() === new Date(now).getFullYear() ? dayOfYear : dayOfAny).format(at);
}

/** What stands between two backticks is code. */
export const CODE = /(?<!`)`(?!`)([^`\n]+)`(?!`)/;
/** A title where only text can stand, such as the name of the window or a sentence. */
export const plainTitle = (title: string): string => title.split(CODE).join("");

/** What a screen reader says for a box, because its colour says it to nobody else. */
export function calledBox(word: string): string {
  const name = word.split("|")[0]!.trim().toLowerCase();
  return name === "note" || !name ? "Note" : name[0]!.toUpperCase() + name.slice(1);
}

/** The work that has this task, if it is a step of one that follows a page. A draft stands below the name of its task. What a
 * step split off has a name that goes on behind the one of the step. */
export const runWith = (key: string): string | undefined => {
  const run = /^sys\/(?:tasks|drafts)\/([^/]+)\/step-\d+(?:[^0-9].*)?$/.exec(key)?.[1];
  return run && `sys/runs/${run}`;
};

const STEPS = "sys/steps/";
/** The id of the page from which these steps were read, or nothing if the key is no such one. An address is written in small
 * letters and an id in capitals, and the server knows no other form of it. */
export const pageRead = (steps: string): string | undefined => (steps.startsWith(STEPS) ? steps.slice(STEPS.length).toUpperCase() : undefined);

/** What the server writes where an agent would ask, while a plan waits. It is no question: the plan has a yes of its own. The
 * words are those of `PLAN_WAITS` in `crates/team/src/planning.rs`. */
const PLAN_WAITS = "its plan waits for a yes";
/** What an agent asks a person, as long as its task waits for that. */
export const askedIn = ({ state, thrown_away: isAway }: Pick<TaskLine, "state" | "thrown_away">): string | undefined => (typeof state === "object" && "waiting" in state && state.waiting !== PLAN_WAITS && !isAway ? state.waiting : undefined);
/** What was thrown away that work needs. No answer helps there: it goes on once that is back. */
export const missesIn = ({ state, thrown_away: isAway }: Pick<TaskLine, "state" | "thrown_away">): string | undefined => (isAway && typeof state === "object" && "waiting" in state ? sentence(state.waiting) : undefined);
/** Whether it waits only because its plan has no yes yet. */
export const waitsWithPlan = ({ state }: Pick<TaskLine, "state">): boolean => typeof state === "object" && "waiting" in state && state.waiting === PLAN_WAITS;
/** The same for one line of a list, where several questions are only a number. */
export const asksIn = (line: Pick<TaskLine, "state" | "asks" | "thrown_away">): string | undefined => {
  const words = askedIn(line);
  return words !== undefined && line.asks !== undefined && line.asks > 1 ? many(line.asks, "question") : words;
};

const two = (part: number) => String(part).padStart(2, "0");
/** The day of this person, as the server writes one. */
export const dayId = (at: Date): string => `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;

/** The name for several of a kind. */
export function manyOf(name: string): string {
  if (/[^aeiou]y$/i.test(name)) return `${name.slice(0, -1)}ies`;
  return /s$/i.test(name) ? name : `${name}s`;
}

/** A number with its unit, as "310 g". The end of a line never parts them. */
export const withUnit = (value: string, unit: string | undefined): string => (value && unit ? `${value}\u00a0${unit}` : value);

/** Where the values of a worked-out property come from. Nobody writes them. */
export const comesFrom = ({ says, unit }: Pick<KindProperty, "says" | "unit">): string | undefined => (says ? `Worked out: ${says}${unit ? ` · in\u00a0${unit}` : ""}` : undefined);

/** The pages without which a value was worked out, in one sentence for each property. */
export const leftOut = (all: WorkedValue["left_out"] = []): string =>
  all
    .map(({ name, empty = 0, unread = 0 }) => {
      const parts = [empty && `${many(empty, "page that has", "pages that have")} no ${name}`, unread && `${many(unread, "page")} where ${empty ? "it" : name} cannot be read`].filter(Boolean);
      return parts.length ? ` Without ${parts.join(", and ")}.` : "";
    })
    .join("");

/** Where a new agent begins. The one that somebody has already comes in at `have`. */
export const NEW_AGENT = "/people?new";
export const OWN_AGENT = "/people?new=have";
