import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Away, Refusal } from "../../client/wire.ts";
import type { Told } from "../../client/answers.ts";
import type { Space } from "../../client/space.ts";
import { FAVOURITES, placesIn } from "../questions.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { Places } from "./places.tsx";
import { Kept } from "./side.tsx";
import { waitsSo } from "./waiting.tsx";

const PREPARES = "the lists of this space are being prepared, 40 % are done";
const behind = new Refusal(503, { code: "behind", message: PREPARES });

/** The side with this answer to the first places and to the favourites. */
const side = (told: Told, kept: Told = told) => {
  const all: Record<string, Told> = { [placesIn("")]: told, [FAVOURITES]: kept };
  const space = { me: { role: "manage" }, answers: { read: (question: string) => all[question] ?? { state: "asking" }, watch: () => () => undefined } } as unknown as Space;
  const going = { place: { before: "", path: "/today", query: new URLSearchParams() }, link: (href: string) => ({ href, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <Kept />
          <Places place="" depth={0} />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};
const fresh = (value: unknown): Told => ({ state: "fresh", answer: { value, at: 1 } });

/// Scenario: web-frame: The side waits for its pages
test("a side that waits says so, and an empty one says something else", () => {
  const EMPTY = "There are no pages yet.";
  const waits = side({ state: "failed", why: behind });
  expect(waits).toContain("Opening your pages…");
  expect(waits).toContain("Opening your favourites…");
  expect(waits).not.toContain(EMPTY);
  // Nobody has been refused yet, so nobody hears of favourites that they may not have.
  const asks = side({ state: "asking" });
  expect(asks).toContain("Opening your pages…");
  expect(asks).not.toContain("avourites");
  // They are for a person with a key of their own. Without one, nothing is said.
  expect(side(fresh({ places: [], total: 0 }), { state: "failed", why: new Refusal(403, { code: "forbidden", message: "favourites are for a person alone" }) })).not.toContain("avourites");
  const empty = side(fresh({ places: [], total: 0 }), fresh({ favourites: [] }));
  expect(empty).toContain(EMPTY);
  expect(empty).not.toContain("Opening");
  expect(empty).not.toContain("avourites");
});

/// Scenario: web-frame: The side waits for its pages
test("if it takes longer, the server says why, and what cannot pass is said at once", () => {
  expect([false, true].map((isLong) => waitsSo(behind, "your pages", isLong))).toEqual(["Opening your pages…", "The lists of this space are being prepared, 40 % are done."]);
  expect(waitsSo(undefined, "your pages", true)).toBe("Opening your pages…");
  expect(waitsSo(new Away("no answer came"), "your pages", false)).toBe("Opening your pages…");
  expect(waitsSo(new Refusal(403, { code: "forbidden", message: "you may not read this" }), "your pages", false)).toBe("You may not read this.");
  expect(waitsSo(new Refusal(404, { code: "not_found", message: "there is no such route" }), "your pages", true)).toBeUndefined();
});
