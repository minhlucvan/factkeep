import { isColor } from "../../design/tile.tsx";
import type { Doc, Page, Reviewed } from "../../client/shapes.ts";
import { isNote } from "../../client/plain.ts";
import { isKey } from "../questions.ts";
import { lastPart, nameOf } from "../words.ts";

/** What stands beside the text of one version, as much of it as a yes needs in words. */
export type Review = Pick<Reviewed, "title_cut" | "text" | "evidence" | "sources" | "sources_total" | "left_out"> & { terms: Omit<Reviewed["terms"], "kind"> };

/** One line. Each name stands for itself, so that nobody's words can look like ours. */
export type Covered = { says: string; names?: readonly { name: string; words?: string; key?: string }[] };

/** The words of the server for a text that nobody marked in another way. */
const ORDINARY = ["proposed", "supported"];
const RUNS = "sys/runs/";
const MOST_LEFT_OUT = 50;
const MOST_WORDS = 60;

const start = (words: string): string => (words.length > MOST_WORDS ? `${words.slice(0, MOST_WORDS)}…` : words);
const day = (at: string): string => at.slice(0, 10);

/** What the program of a folder writes beside each page that it brings. The page says by itself in which folder it is kept,
 * so exactly these words are no news, whoever left them there. */
export const isOnlyFolder = (text: string | null | undefined, file: Page["from_file"] | undefined): boolean => Boolean(file) && text?.trim() === `From the folder ${lastPart(file!.folder)}.`;
/** Whether these can be such words. Only the page knows it. */
export const isLikeFolder = (text: string | null | undefined): boolean => /^From the folder \S+\.$/.test(text?.trim() ?? "");

/** What a yes covers and a reader does not see in the text. An ordinary page has none of it. `links` says which links lead
 * to a page of this space: one press on them shows where. `called` has the names that people gave to what it rests on.
 * `saysOnlyFolder` says that its text is what a program says of each page that it brings from a folder. */
export function coversOf(review: Review, doc: Doc | undefined, links: Readonly<Record<string, unknown>>, called: Readonly<Record<string, string>> = {}, saysOnlyFolder = false): Covered[] {
  const source = (key: string, words: string) => {
    // A run has no name of its own. Whoever wrote this can name any, so nothing says that it is the one of this page.
    if (key.startsWith(RUNS)) return named("a work that was started", [key.slice(RUNS.length), words].filter(Boolean).join(", "));
    const name = Object.hasOwn(called, key) ? called[key]! : isPerson(key) ? nameOf(key) : undefined;
    return name === undefined ? named(key, words) : { ...named(name, words), key };
  };
  const { terms, evidence, sources } = review;
  const all: Covered[] = [];
  const { led, titles, code, words, closed, notes } = unseenIn(doc);
  const outside = [...led].filter(([to]) => !Object.hasOwn(links, to));
  if (outside.length) all.push({ says: "Links that lead to", names: outside.map(([name, words]) => named(name, start(words.trim()))) });
  if (titles.size) all.push({ says: "Words that show only when the mouse rests on a link:", names: [...titles].map((name) => ({ name })) });
  if (notes.length) all.push({ says: "Notes that only agents read:", names: notes.map((name) => ({ name })) });
  if (code.size) all.push({ says: "Words beside its code:", names: [...code].map((name) => ({ name })) });
  if (words.size) all.push({ says: "Words that only the source of a box has:", names: [...words].map((name) => ({ name })) });
  if (closed.length) all.push({ says: closed.length === 1 ? "A part that is closed, and has more words in it:" : "Parts that are closed, and have more words in them:", names: closed.map((name) => ({ name })) });
  if (!doc && review.left_out?.length) all.push({ says: `Words in its source that are not shown: ${review.left_out.join(" ")}${review.left_out.length >= MOST_LEFT_OUT ? " and maybe more" : ""}` });
  if (review.title_cut) all.push({ says: "The title is longer than it is shown." });
  if (review.text && !saysOnlyFolder) all.push({ says: `What its writer says about it: ${review.text}` });
  // What it rests on names it once more, with its version.
  const rests = Object.values(sources).map(({ key }) => key);
  const madeFrom = evidence.filter(({ source, quote }) => quote || !rests.includes(source));
  if (madeFrom.length) all.push({ says: "What it was made from:", names: madeFrom.map(({ source: from, quote }) => source(from, quote ?? "")) });
  if (review.sources_total > 0) {
    const first = Object.values(sources);
    const isAll = first.length >= review.sources_total;
    const names = first.map(({ key, version, value, missing, problem }) => source(key, [`version ${version}`, missing || problem ? "it cannot be read" : value && value !== called[key] && start(value)].filter(Boolean).join(", ")));
    all.push({ says: isAll ? "What it rests on:" : `The first ${first.length} of ${review.sources_total} things that it rests on:`, names });
  }
  if (!ORDINARY.includes(terms.status)) all.push({ says: `Its writer marked it as ${terms.status}.` });
  const { from, until } = terms.valid ?? {};
  if (from || until) all.push({ says: `It holds${from ? ` from ${day(from)}` : ""}${until ? ` until ${day(until)}` : ""}.` });
  if (terms.public_at) all.push({ says: `It is public since ${day(terms.public_at)}.` });
  if (terms.due) all.push({ says: `Someone should look at it again by ${day(terms.due)}.` });
  return all;
}

/** People and agents have their name in their key. */
const isPerson = (key: string): boolean => /^(agents|people)\//.test(key);
/** What it was made from and what it rests on, if that can be a key. */
export const sourcesOf = ({ evidence, sources }: Pick<Review, "evidence" | "sources">): string[] => [...new Set([...evidence.map(({ source }) => source), ...Object.values(sources).map(({ key }) => key)])].filter(isKey);

const named = (name: string, words: string) => ({ name, ...(words && { words }) });

/** What others write for the kind of a box. Its colour says as much to a person, and any other word they have to see. */
const KINDS = "note info todo abstract summary tldr tip hint important success check done question help faq warning caution attention danger error bug failure fail missing example quote cite".split(" ");

const saidIn = (node: Doc | undefined): string => node?.text ?? (node?.content ?? []).map(saidIn).join("");

/** Where links lead, their titles, notes for agents, names beside code, the words of boxes, and the titles of closed parts. */
function unseenIn(doc: Doc | undefined) {
  const [led, titles, code] = [new Map<string, string>(), new Set<string>(), new Set<string>()];
  const [boxes, closed, notes] = [new Set<string>(), [] as string[], [] as string[]];
  const walk = ({ type, text, attrs, marks, content }: Doc): void => {
    const words = text ?? String(attrs?.["text"] ?? "");
    for (const { type, attrs } of marks ?? []) {
      if (type !== "link") continue;
      const href = String(attrs?.["href"] ?? "");
      if (href.trim() !== words.trim()) led.set(href, (led.get(href) ?? "") + words);
      if (attrs?.["title"]) titles.add(String(attrs["title"]));
    }
    if ((type === "asIs" || type === "asIsWords") && isNote(words)) notes.push(words.replace(/<!--|-->/g, " ").replace(/\s+/g, " ").trim() || "an empty one");
    const language = type === "codeBlock" ? String(attrs?.["language"] ?? "") : "";
    // The name of a language says nothing to a person, and anything else does.
    if (language && !/^[a-z]{1,12}$/.test(language)) code.add(language);
    const box = type === "callout" || type === "toggle" ? String(attrs?.["word"] ?? "") : "";
    const [kind = "", ...more] = box.toLowerCase().split("|");
    if (box && !(KINDS.includes(kind) && more.every((one) => isColor(one)))) boxes.add(box);
    if (attrs?.["fold"] === "closed") closed.push(saidIn(content?.[0]) || "without a title");
    content?.forEach(walk);
  };
  if (doc) walk(doc);
  return { led, titles, code, words: boxes, closed, notes };
}
