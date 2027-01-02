import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext } from "../using.tsx";
import { MadeFor, type OfWork } from "./of-work.tsx";

const going = { link: () => ({ href: "", onOpen: () => undefined }) } as unknown as Going;
const space = { read: () => ({}), hold: () => () => undefined, me: { name: "people/ana", role: "approve" } } as unknown as Space;
const said = (letOn?: string | null) => {
  const result: OfWork = { by: "agents/writer", work: { key: "website/releases/14", title: "Release 14" }, goes: undefined };
  const drawn = renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <MadeFor result={result} letOn={letOn} />
      </GoingContext>
    </SpaceContext>,
  );
  return drawn.replaceAll(/<[^>]*>/g, "");
};

/// Scenario: page-runs: The next agent gets a draft that is not signed
test("a result that a person let on says so, and never that it is approved", () => {
  const words = "let the work go on with this, and it is not signed yet.";
  expect(said("people/ana")).toContain(`Ana ${words}`);
  expect(said(null)).toContain(`A person ${words}`);
  expect(said("people/ana")).not.toMatch(/approved|said yes/);
  expect(said()).not.toContain(words);
});
