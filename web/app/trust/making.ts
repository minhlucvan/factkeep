import type { PageAt } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";

const LONGEST = 60;
const TRIES = 20;

/** Makes an empty policy with this title, and says where it stands. If the name is taken, the next free one is used.
 *
 * Not a precedent: the page of a page has the same as `makePage`. When both are in one app, that one stays. */
export async function makePolicy(space: Pick<Space, "act">, title: string, touches: readonly string[]): Promise<string> {
  const letters = title.toLowerCase().replaceAll("đ", "d").replaceAll("ß", "ss").normalize("NFKD").replace(/\p{M}/gu, "");
  const name = letters.replace(/[^a-z0-9]+/g, "-").slice(0, LONGEST).replace(/^-+|-+$/g, "") || "page";
  for (let turn = 1; ; turn++) {
    const key = `policies/${name}${turn === 1 ? "" : `-${turn}`}`;
    try {
      // Without `saw` the server only makes a new one, so nobody's page is replaced.
      return (await space.act<PageAt>("/v1/do/page.save", { key, title, text: "" }, touches)).key;
    } catch (why) {
      if (!(why instanceof Refusal) || why.code !== "exists" || turn === TRIES) throw why;
    }
  }
}
