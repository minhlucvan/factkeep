import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { BringIn, Review } from "./index.tsx";
import { scanOf, startsTicked } from "./plan.ts";

const renderPage = (role: "manage" | "read"): string => {
  const space = { me: { name: "people/ana", role, title: "My space" }, answers: { read: () => ({ state: "asking" }), watch: () => () => undefined } } as unknown as Space;
  const going = { place: { before: "", path: "/bring-in", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <BringIn />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

/// Scenario: create-a-space: The form is one dialog over Home from every entry
test("the page offers a folder before anything comes in, and leads to the one form over Home", () => {
  const html = renderPage("manage");
  expect(html).toContain("data-bring-in");
  expect(html).toContain("Bring in notes");
  expect(html).toContain("Choose a folder");
  expect(html).toContain('type="file"');
  expect(html).toContain("A copy comes in");
  expect(html).not.toContain("Bring in 1 note");
  // A manager's way to make a space from several folders is the one form over Home, not a page.
  expect(html).toContain("Making a new space from several folders or files?");
  expect(html).toContain('href="/home?create-space"');
  expect(html).not.toContain('href="/create-space"');
});

/// Scenario: notes-import: Someone who may only read sees no way to bring notes in
test("someone who may only read sees no way to bring notes in", () => {
  const html = renderPage("read");
  expect(html).toContain("You may only read");
  expect(html).not.toContain("Choose a folder");
  expect(html).not.toContain('type="file"');
});

test("review lists the names, the count and the warning", () => {
  const scan = scanOf([
    { path: "Tea notes/Tea.md", size: 10 },
    { path: "Tea notes/Customers.md", size: 10 },
  ]);
  const html = renderToStaticMarkup(
    <Review scan={scan} selected={startsTicked(scan)} onToggle={() => undefined} onAll={() => undefined} onNone={() => undefined} onChooseAgain={() => undefined} onImport={() => undefined} />,
  );
  expect(html).toContain("2 notes found");
  expect(html).toContain("Customers.md");
  expect(html).toContain("may hold private information");
  expect(html).toContain("Bring in 1 note");
  expect(html).not.toContain("Bring in 2 notes");
});