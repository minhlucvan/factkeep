import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Refusal } from "../../client/wire.ts";
import { tabsWith } from "./panel.tsx";
import { SpaceContext } from "../using.tsx";
import { CommentsHere, CommentsTab, type Comments } from "./comments.tsx";

const old = new Refusal(404, { code: "not_found", message: "there is no such route" });
const comments = (why: unknown) => ({ here: [], atWords: [], page: "teas/zhu", isThere: false, isKnown: why !== old, speaks: true, why, who: [], answerers: [] }) as unknown as Comments;
const drawn = (what: React.ReactNode) => renderToStaticMarkup(<SpaceContext value={{ words: {} } as never}>{what}</SpaceContext>);

test("a server that knows no comments has no place for them, and nobody reads why", () => {
  expect(drawn(<><CommentsHere comments={comments(old)} /><CommentsTab comments={comments(old)} /></>)).toBe("");
  expect(tabsWith(false).map(({ name }) => name)).toEqual(["Contents", "Links", "History"]);
  // Any other reason is said.
  expect(drawn(<CommentsHere comments={comments(new Error("the server is away"))} />)).toContain("The server is away.");
  expect(tabsWith(true)).toHaveLength(4);
});
