import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { CleanSpace } from "./clean-space.tsx";
import type { CleanSource } from "./clean.ts";

const sources: CleanSource[] = [
  {
    id: "folder",
    kind: "folder",
    name: "Tea notes",
    files: [
      { path: "Tea notes/Tea.md", size: 10 },
      { path: "Tea notes/Customers.md", size: 10 },
      { path: "Tea notes/photo.png", size: 10 },
    ],
  },
  { id: "files", kind: "files", name: "Individual files", files: [{ path: "Pricing.md", size: 10 }] },
];

const renderPage = (role: "manage" | "work" | "read", startWith?: CleanSource[]): string => {
  const space = {
    me: { name: "people/ana", role, title: "My space" },
    answers: { read: () => ({ state: "asking" }), watch: () => () => undefined },
    act: async () => {
      throw new Error("no action while drawing");
    },
  } as unknown as Space;
  const going = { place: { before: "", path: "/clean-space", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <CleanSpace startWith={startWith} />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

test("the page offers folders and files before anything is made", () => {
  const html = renderPage("manage");
  expect(html).toContain("data-clean-space");
  expect(html).toContain("Make a clean space");
  expect(html).toContain("Add a folder");
  expect(html).toContain("Add files");
  expect(html).not.toContain("Create space with");
});

/// Scenario: clean-space: Sources are reviewed by name before a space is made
test("sources are reviewed by name before a space is made", () => {
  const html = renderPage("manage", sources);
  expect(html).toContain("3 notes found in 2 sources.");
  expect(html).toContain("1 other file stays out.");
  expect(html).toContain("Tea notes");
  expect(html).toContain("Individual files");
  expect(html).toContain("Customers.md");
  expect(html).toContain("May hold private information");
  expect(html).toContain("Create space with 2 notes");
  expect(html).toContain('value="Clean space"');
  expect(html).not.toContain("Create space with 3 notes");
});

/// Scenario: clean-space: Only someone who may manage makes a clean space
test("only someone who may manage makes a clean space", () => {
  const read = renderPage("read");
  expect(read).toContain("You may only read");
  expect(read).not.toContain("Add a folder");
  expect(read).not.toContain("type=\"file\"");
  expect(read).not.toContain("Create space with");
  const work = renderPage("work");
  expect(work).toContain("Only someone who looks after this space can make a new one.");
  expect(work).toContain('href="/bring-in"');
  expect(work).not.toContain("Add a folder");
  expect(work).not.toContain("type=\"file\"");
});
