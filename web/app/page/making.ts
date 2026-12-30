import type { ChangedCollection, Doc, PageAt, PageSaved } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import type { SignName } from "../../design/signs.tsx";
import type { Tone } from "../../design/tile.tsx";
import { UNTITLED } from "../../design/title.tsx";
import type { PartOf } from "../folder/index.tsx";
import { firstKeys } from "./first-keys.ts";
import { belowOf, KINDS as KINDS_ASKED, placesIn, touchedBy } from "../questions.ts";
import { nameFrom } from "../words.ts";
import { asLine, lineOf, withTitle } from "./editor/title.ts";

/** So many pages of one name in one place are enough. */
const TRIES = 20;

/** Makes an empty page with this title below another one, or at the top. */
export const makePage = (space: Pick<Space, "act">, title: string, below: string, touches: readonly string[] = []): Promise<{ key: string; title: string }> => make(space, title, (below && `${below}/`) + nameFrom(title), [], touches);

const text = (words: string): Doc[] => (words ? [{ type: "text", text: words }] : []);
const paragraph = (words = ""): Doc => ({ type: "paragraph", content: text(words) });
const heading = (words: string): Doc => ({ type: "heading", attrs: { level: 3 }, content: text(words) });
const list = (type: "bulletList" | "orderedList"): Doc => ({ type, content: [{ type: "listItem", content: [paragraph()] }] });
/** What stands above the text and is no part of it: the sign, its colour and the first properties. */
const front = (all: Record<string, string>): Doc => ({ type: "front", attrs: { text: ["---", ...Object.entries(all).map(([name, value]) => `${name}: ${value}`), "---"].join("\n") } });

type Kind = { name: string; says: string; sign: SignName; tone: Tone; parts: (day: string) => Doc[]; views?: { name: string; layout: "table" }[] };

/** What a new page can begin as, in the order of the window. A file waits until the app can take one. */
export const KINDS = {
  page: { name: "Empty page", says: "Just write", sign: "doc", tone: "grey", parts: () => [] },
  meeting: { name: "Meeting notes", says: "The day, what we talked about, what we decided", sign: "people", tone: "teal", parts: (day) => [front({ icon: "people", color: "teal", Date: day }), heading("What we talked about"), list("bulletList"), heading("What we decided")] },
  decision: { name: "Decision", says: "What we decided, why, what would change our mind", sign: "bulb", tone: "yellow", parts: () => [front({ icon: "bulb", color: "yellow" }), ...["What we decided", "Why", "What would change our mind"].map(heading)] },
  how: {
    name: "How we do it",
    says: "When you need this, the steps, what often goes wrong",
    sign: "book",
    tone: "blue",
    parts: () => [front({ icon: "book", color: "blue" }), { type: "callout", attrs: { word: "note|blue", tone: "blue", fold: null, next: "wrap" }, content: [paragraph("When you need this")] }, heading("Steps"), list("orderedList"), heading("What often goes wrong")],
  },
  collection: { name: "Collection", says: "Pages with properties, as a table or a board", sign: "sheet", tone: "teal", parts: () => [front({ icon: "sheet", color: "teal" })], views: [{ name: "Table", layout: "table" }] },
} as const satisfies Record<string, Kind>;
export type Template = keyof typeof KINDS;
/** What a new page begins as: a template of the app, a page for tasks, or one of a kind that the server knows. */
export type KindOfPage = Template | "tasks" | `types/${string}`;
const isOfKind = (kind: KindOfPage): kind is `types/${string}` => kind.startsWith("types/");
/** A page whose text is only the tasks that belong to it. */
const TASKS: PartOf = { show: "tasks", to: "#", title: "Tasks", kind: null, view: null, whole: false };

const LOOKS = { table: { icon: "sheet", color: "blue" }, tasks: { icon: "list", color: "pink" }, pages: { icon: "doc", color: "blue" } };
/** Makes a page of its own for a part of a text. It shows the same place, and the part goes on doing so too. */
export async function ownPage(space: Pick<Space, "act">, part: PartOf, place: string): Promise<{ key: string; version: number }> {
  const node: Doc = { type: "part", attrs: { ...part, to: `/${place}`, whole: true } };
  return make(space, part.title, `${place}/${nameFrom(part.title)}`, [front(LOOKS[part.show]), node].map((node) => ({ node })), [placesIn(place)]);
}

/** The page that was made here a moment ago. Whoever comes to it writes its title first. */
let begun: string | undefined;
export const willBegin = (key: string): void => void (begun = key);
export function wasBegun(key: string): boolean {
  if (begun !== key) return false;
  begun = undefined;
  return true;
}

/** The pages of new work that were begun in this window, each with its task as it was then. */
export const workBegun = new Map<string, PageAt>();

/** Makes a page of this kind at once. It has no title yet, so nothing in its address says one. `why` is what did not work
 * although the page is there. What the person types until then is kept for it. */
export async function beginPage(...asked: Parameters<typeof begin>): ReturnType<typeof begin> {
  firstKeys.keep();
  try {
    return await begin(...asked);
  } catch (why) {
    firstKeys.drop();
    throw why;
  }
}

async function begin(space: Pick<Space, "act">, kind: KindOfPage, below: string, now = new Date()): Promise<{ key: string; why?: unknown }> {
  const first = `${below && `${below}/`}untitled-${letters(6)}`;
  if (isOfKind(kind)) {
    // The server gives it the text and the sign of its kind.
    const { key } = await free(first, (key) => space.act<PageAt>("/v1/do/page.begin", { key, title: UNTITLED, kind }, [placesIn(below), belowOf(kind), KINDS_ASKED]));
    begun = key;
    return { key };
  }
  const { parts, views }: Pick<Kind, "parts" | "views"> = kind === "tasks" ? { parts: (_day) => [front(LOOKS.tasks), { type: "part", attrs: TASKS }] } : KINDS[kind];
  // The day where this person is. This language writes it as the pages do.
  const left = parts(now.toLocaleDateString("sv")).map((node) => ({ node }));
  const { key } = await make(space, UNTITLED, first, left);
  begun = key;
  try {
    if (views) await space.act<ChangedCollection>("/v1/do/collection.change", { in: key, what: { views: views.map((one) => ({ id: "", ...one })) } }, [belowOf(key)]);
  } catch (why) {
    return { key, why };
  }
  return { key };
}

/** Keeps what was typed for a new page that its person left before one could write in it. */
export async function keepTyped(space: Space, key: string, title: string, lines: readonly string[]): Promise<void> {
  const added = lines.filter((line) => line.trim()).map((line) => ({ node: paragraph(line) }));
  const called = title.replace(/\s+/g, " ").trim();
  if (!called && !added.length) return;
  const { doc, version, title: before } = await space.asStored(key);
  const left = [...(doc?.content ?? []).map((_, same) => ({ same })), ...added];
  await space.act<PageSaved>("/api/page/save", { key, saw: version, title: called || before, left }, touchedBy(key));
}

const letters = (many: number): string => [...crypto.getRandomValues(new Uint8Array(many))].map((byte) => (byte % 36).toString(36)).join("");

/** The same without the marks of values. The copy has none of the sources, so it says what one sees. */
const seen = (part: Doc): Doc => ({
  ...part,
  ...(part.marks && { marks: part.marks.filter(({ type }) => type !== "value") }),
  ...(part.content && { content: part.content.map(seen) }),
});

/** Whether a value is in it that nobody can tell any more. */
const isLost = ({ marks, content }: Doc): boolean => (marks ?? []).some(({ type, attrs }) => type === "value" && attrs?.["shown"] === attrs?.["stored"]) || (content ?? []).some(isLost);

/** Makes another page beside this one, with the same words. */
export async function copyPage(space: Space, key: string): Promise<{ key: string; title: string; isLost: boolean }> {
  // As it is stored, letter by letter.
  const { title, doc } = await space.asStored(key);
  if (!doc) throw new Error("this page cannot be copied, because its text cannot be read as parts");
  const name = `${title} copy`;
  // A heading that only repeats the title follows it.
  const parts = (withTitle(doc, title).content ?? []).map((part) => (part.type === "titleLine" ? lineOf(asLine(part), name) : seen(part as Doc)));
  const made = await make(space, name, `${key}-copy`, parts.map((part) => ({ node: part as Doc })));
  return { ...made, isLost: isLost(doc) };
}

async function make(space: Pick<Space, "act">, title: string, first: string, left: readonly { node: Doc }[], touches: readonly string[] = []): Promise<{ key: string; title: string; version: number }> {
  const page = await free(first, (key) => space.act<PageSaved>("/api/page/save", { key, title, left }, touches));
  return { key: page.key, title: page.title, version: page.version };
}

/** Nobody's page is ever replaced: if the name is taken, the next free one is used. */
async function free<Made>(first: string, act: (key: string) => Promise<Made>): Promise<Made> {
  for (let turn = 1; ; turn++) {
    try {
      return await act(turn === 1 ? first : `${first}-${turn}`);
    } catch (why) {
      if (!(why instanceof Refusal) || why.code !== "exists" || turn === TRIES) throw why;
    }
  }
}
