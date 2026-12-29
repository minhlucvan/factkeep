import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { MandateLine } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { WithoutAsking } from "./mandates.tsx";

const drawn = (all: MandateLine[], role = "approve") =>
  renderToStaticMarkup(
    <SpaceContext value={{ me: { name: "people/ana", role } } as unknown as Space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={{ link: (to: string) => ({ href: to, onOpen: () => undefined }) } as unknown as Going}>
          <WithoutAsking all={all} why={undefined} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
const one = { mandate: "mandates/tea", title: "Tea prices", approved: 1, around: [], given_at: "2026-12-01T08:00:00Z", accepted: 0, refused: 0, corrected: 0, asked_a_person: 0, says: { covers: { from: ["agents"] }, until: "2027-06-30", per_day: 5 } } as unknown as MandateLine;

/// Scenario: web-frame: The page of the mandates
test("the page of the mandates begins one with a word, and says nothing twice", () => {
  const html = drawn([one]);
  expect(html).toContain(">New mandate</a>");
  expect(html).not.toContain("What agents may do without asking</h3>");
  expect(html).not.toContain("Pause all");
  expect(drawn([one], "read")).not.toContain("New mandate");
});
