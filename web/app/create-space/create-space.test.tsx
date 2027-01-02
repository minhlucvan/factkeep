import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { CreateSpaceForm, Finished, NoDesktop } from "./index.tsx";
import { DEFAULT_PROMPT, type Source } from "./space.ts";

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
  const going = { place: { before: "", path: "/home", query: new URLSearchParams("create-space") }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

const renderForm = (
  more: {
    role?: "manage" | "work" | "read";
    startWith?: Source[];
    startHow?: "process" | "ai";
    startAi?: "built-in" | "claude";
    startClaude?: "claude-code" | "cowork";
    startPrompt?: string;
  } = {},
): string =>
  wrap(
    <CreateSpaceForm
      startWith={more.startWith}
      startHow={more.startHow}
      startAi={more.startAi}
      startClaude={more.startClaude}
      startPrompt={more.startPrompt}
    />,
    more.role ?? "manage",
  );

const at = (html: string, words: string): number => html.indexOf(words);

/// Scenario: create-a-space: The form starts as a plain space with the default prompt
/// Scenario: create-a-space: Creating a space without AI is the default on the page
test("the form asks for a name, a prompt prefilled with the default, files and how to make it, with one button Create space", () => {
  const html = renderForm();
  expect(html).toContain("data-create-space");
  // The order: name, prompt, files, how, button.
  for (const part of ["Name of the new space", "What should this space be?", "Files and folders", "How to make it?", ">Create space</button>"]) {
    expect(at(html, part), part).toBeGreaterThan(-1);
  }
  expect(at(html, "Name of the new space")).toBeLessThan(at(html, "What should this space be?"));
  expect(at(html, "What should this space be?")).toBeLessThan(at(html, "Files and folders"));
  expect(at(html, "Files and folders")).toBeLessThan(at(html, "How to make it?"));
  expect(at(html, "How to make it?")).toBeLessThan(at(html, ">Create space</button>"));
  // The prompt is already filled in with the default, and it is not hidden.
  expect(html).toContain(DEFAULT_PROMPT);
  expect(html).toContain(">From a script or process<");
  expect(html).toContain(">With AI<");
  expect(html).toContain("Plain space — starter pages and files copied in");
  // The old page's controls are gone.
  expect(html).not.toContain("Start with AI");
  expect(html).not.toContain("Assistant: admin");
  expect(html).not.toContain("Create space and task");
  expect(html).not.toContain("What should the space be for?");
  // No key, account or setup wall on the plain path.
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("account");
  expect(html).not.toContain("Keep your key");
  // An edited prompt may go back to the default.
  const edited = renderForm({ startPrompt: "Keep prices together." });
  expect(edited).toContain("Keep prices together.");
  expect(edited).toContain("Reset to default");
  expect(renderForm()).not.toContain("Reset to default");
});

/// Scenario: create-a-space: With AI, one chooses Built-in or Claude
test("with AI one chooses Built-in or Claude, the prompt stays, and the button still says Create space", () => {
  const builtIn = renderForm({ startHow: "ai" });
  expect(builtIn).toContain("Built-in");
  expect(builtIn).toContain("Claude");
  expect(builtIn).toContain("DeepSeek · deepseek-flash");
  expect(builtIn).toContain("works by itself");
  expect(builtIn).toContain("works in its window");
  expect(builtIn).toContain("no key needed from Factkeep");
  // The prompt still stands with the person's words, not hidden behind the choice.
  expect(builtIn).toContain(DEFAULT_PROMPT);
  expect(at(builtIn, "What should this space be?")).toBeLessThan(at(builtIn, "How to make it?"));
  // One main button, still Create space.
  expect(builtIn).toContain(">Create space</button>");
  expect(builtIn).not.toContain("Create space and task");
  expect(builtIn).toContain("Ask your AI to make the space");
  expect(builtIn).not.toContain("Assistant: admin");

  const claude = renderForm({ startHow: "ai", startAi: "claude" });
  expect(claude).toContain("Claude Code");
  expect(claude).toContain("Claude Cowork");
  expect(claude).toContain(">Create space</button>");
  // Cowork is a choice of the program, and the task waits for Claude in To do.
  expect(claude).toContain("Claude Code / Cowork");
  expect(claude).toContain("waits for Claude in To do");
  const cowork = renderForm({ startHow: "ai", startAi: "claude", startClaude: "cowork" });
  expect(cowork).toContain("Claude Cowork");
  expect(cowork).toContain('value="cowork"');
});

/// Scenario: create-a-space: Only the plain way exists for now
test("from a script or process, Plain space is the one available way and a quiet note says a script or playbook is not here yet", () => {
  const html = renderForm({ startHow: "process" });
  expect(html).toContain("Plain space — starter pages and files copied in");
  expect(html).toContain("not here yet");
  expect(html).not.toContain("Run a script");
  expect(html).not.toContain("Use a playbook");
  // A choice is offered for How, never a fake disabled script or playbook.
  expect(html).toContain('type="radio"');
  expect(html).not.toMatch(/disabled=""[^>]*>[^<]*(script|playbook)/i);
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

/// Scenario: create-a-space: Only someone who may manage creates a space
test("only someone who may manage makes a new space", () => {
  const read = renderForm({ role: "read" });
  expect(read).toContain("You may only read");
  expect(read).not.toContain("Add a folder");
  expect(read).not.toContain("How to make it?");
  expect(read).not.toContain('type="file"');
  const work = renderForm({ role: "work" });
  expect(work).toContain("Only someone who looks after this space can make a new one.");
  expect(work).toContain('href="/bring-in"');
  expect(work).not.toContain("Add a folder");
  expect(work).not.toContain('type="file"');
});

/// Scenario: create-a-space: A built-in that cannot start here says so and offers Claude
test("a built-in with no desktop app on this Mac says so plainly and offers Claude, never that it started", () => {
  const html = renderToStaticMarkup(
    <NoDesktop
      onClaude={() => undefined}
      link={(to) => ({ href: to, onOpen: () => undefined })}
      address="new-address"
      page="set-up-this-space"
    />,
  );
  expect(html).toContain("A built-in agent works by itself in the Factkeep app on a Mac");
  expect(html).toContain("Open Factkeep on the Mac that runs this space, or open Claude Code instead");
  // It never says that admin started.
  expect(html).not.toContain("Works by itself");
  expect(html).not.toContain("Starting");
  expect(html).toContain("Use Claude instead");
  expect(html).toContain("Open the task");
  expect(html).toContain('href="/s/new-address/pages/set-up-this-space"');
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
  expect(html).toContain('href="/s/new-address/home"');
  expect(html).toContain("page x");
  expect(html).toContain("That page could not be saved.");
  expect(html).not.toContain("never-shown");
  expect(html).toContain("Back to Home");
});
