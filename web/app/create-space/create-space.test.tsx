import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { CreateSpaceForm, Finished } from "./index.tsx";
import type { Source } from "./space.ts";

const folder: Source[] = [
  {
    id: "s1",
    kind: "folder",
    name: "Tea notes",
    files: [
      { path: "Tea notes/Shop/Evening.md", size: 10 },
      { path: "Tea notes/photo.png", size: 10 },
      { path: "Tea notes/.hidden.md", size: 10 },
    ],
  },
  { id: "s2", kind: "files", name: "Individual files", files: [{ path: "Pricing.md", size: 10 }] },
];

const wrap = (what: React.ReactNode, role: "manage" | "work" | "read" = "manage") => {
  const space = {
    me: { name: "people/ana", role, title: "My space", workspace: "aaa" },
    answers: { read: () => ({ state: "asking" }), watch: () => () => undefined, again: () => undefined },
    act: async () => {
      throw new Error("no action while drawing");
    },
    keepFile: async () => undefined,
  } as unknown as Space;
  const going = { place: { before: "", path: "/create-space", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

const renderForm = (more: { role?: "manage" | "work" | "read"; startWith?: Source[]; startAi?: boolean } = {}): string =>
  wrap(<CreateSpaceForm startWith={more.startWith} startAi={more.startAi} />, more.role ?? "manage");

/// Scenario: create-a-space: Creating a space without AI is the default on the page
test("the page offers a name, files of any kind and Create space, with Start with AI off by default", () => {
  const html = renderForm();
  expect(html).toContain("data-create-space");
  expect(html).toContain("Create a space");
  expect(html).toContain("Name of the new space");
  expect(html).toContain("Add a folder…");
  expect(html).toContain("Add files…");
  expect(html).toContain("Start with AI");
  expect(html).toContain(">Create space</button>");
  // AI is a choice, not the default: no assistant and no instruction field stand there yet.
  expect(html).not.toContain("Assistant: admin");
  expect(html).not.toContain("What should the space be for?");
  expect(html).not.toContain("Create space and task");
  // No key, account or setup wall on the plain path.
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("account");
  expect(html).not.toContain("Keep your key");
});

/// Scenario: create-a-space: Every kind of file is accepted
test("files of every kind are listed, and hidden names are counted as left out", () => {
  const html = renderForm({ startWith: folder });
  expect(html).toContain("3 files in 2 sources.");
  expect(html).toContain("1 hidden name stays out.");
  expect(html).toContain("Shop/Evening.md");
  expect(html).toContain("photo.png");
  expect(html).toContain("Pricing.md");
  expect(html).toContain("Tea notes");
  expect(html).toContain("Individual files");
  expect(html).not.toContain("only Markdown");
  expect(html).not.toContain("Pictures and other files stay out");
});

/// Scenario: create-a-space: The form names the assistant and what the space is for
test("Start with AI says the task is for admin and asks what the space is for; it makes the space and its task", () => {
  const html = renderForm({ startWith: folder, startAi: true });
  expect(html).toContain("Assistant: admin");
  expect(html).toContain("the built-in assistant of the new space");
  expect(html).toContain("What should the space be for?");
  expect(html).toContain("placeholder=\"What is this space for?");
  // The one main button makes the space and its task; the hand-over happens on the task page.
  expect(html).toContain("Create space and task");
  expect(html).not.toContain(">Create space</button>");
  expect(html).toContain("Hand over");
  expect(html).toContain("Set up this space");
  expect(html).toContain("onboarding task");
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("Sign in");
});

/// Scenario: create-a-space: Only someone who may manage creates a space
test("only someone who may manage makes a new space", () => {
  const read = renderForm({ role: "read" });
  expect(read).toContain("You may only read");
  expect(read).not.toContain("Add a folder");
  expect(read).not.toContain("Start with AI");
  expect(read).not.toContain("type=\"file\"");
  const work = renderForm({ role: "work" });
  expect(work).toContain("Only someone who looks after this space can make a new one.");
  expect(work).toContain('href="/bring-in"');
  expect(work).not.toContain("Add a folder");
  expect(work).not.toContain("type=\"file\"");
});

test("a done screen says what was made, what did not come in, and opens the new space", () => {
  const made: SpaceMade = { address: "new-address", name: "Tea shop", you: "people/ana", secret: "never-shown" };
  const html = wrap(
    <Finished
      made={made}
      result={{ pages: [{ title: "A" }, { title: "B" }, { title: "C" }], failed: [{ path: "page x", why: "That page could not be saved." }] }}
      link={(to) => ({ href: to, onOpen: () => undefined })}
    />,
  );
  expect(html).toContain("Made “Tea shop” with 3 pages");
  expect(html).toContain("href=\"/s/new-address/home\"");
  expect(html).toContain("page x");
  expect(html).toContain("That page could not be saved.");
  expect(html).not.toContain("never-shown");
  expect(html).toContain("Back to Home");
});
