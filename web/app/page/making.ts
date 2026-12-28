import type { Doc, PageSaved } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { asLine, lineOf, withTitle } from "./editor/title.ts";

/** The longest name that is still easy to read in an address. */
const LONGEST = 60;
/** So many pages of one name in one place are enough. */
const TRIES = 20;

/** The name of a page in its address, from its title. A title without such letters has none, and its page is a `page`. */
export function nameFrom(title: string): string {
  const letters = title.toLowerCase().replaceAll("đ", "d").replaceAll("ß", "ss").normalize("NFKD").replace(/\p{M}/gu, "");
  const name = letters.replace(/[^a-z0-9]+/g, "-").slice(0, LONGEST).replace(/^-+|-+$/g, "");
  return name || "page";
}

/** Makes an empty page with this title below another one, or at the top. */
export const makePage = (space: Pick<Space, "act">, title: string, below: string, touches: readonly string[] = []): Promise<{ key: string; title: string }> => make(space, title, (below && `${below}/`) + nameFrom(title), [], touches);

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

/** Nobody's page is ever replaced: if the name is taken, the next free one is used. */
async function make(space: Pick<Space, "act">, title: string, first: string, left: readonly { node: Doc }[], touches: readonly string[] = []): Promise<{ key: string; title: string }> {
  for (let turn = 1; ; turn++) {
    const key = turn === 1 ? first : `${first}-${turn}`;
    try {
      const page = await space.act<PageSaved>("/api/page/save", { key, title, left }, touches);
      return { key: page.key, title: page.title };
    } catch (why) {
      if (!(why instanceof Refusal) || why.code !== "exists" || turn === TRIES) throw why;
    }
  }
}
