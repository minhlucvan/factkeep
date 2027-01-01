import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Told } from "../../client/answers.ts";
import type { Agents, SpaceMade, Tasks } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { AGENTS } from "../questions.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { BUILD_TASKS, pageReadOf } from "./build.ts";
import { CreateSpace, CreateSpaceForm, Finished } from "./index.tsx";
import { briefKey, briefText, planKey, type BuildMeta, type Source } from "./space.ts";

const fresh = (value: unknown): Told => ({ state: "fresh", answer: { value, at: 1 } });
const asking = { state: "asking" } as const;
const ID = "b1";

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

const agent = (name: string, job: string) => ({
  agent: `agents/${name}`,
  job,
  seat: { place: "writes", window: true, tools: {} },
  stands: "approved",
  quiet: false,
});

const wrap = (what: React.ReactNode, all: Record<string, Told>, role: "manage" | "work" | "read" = "manage") => {
  const space = {
    me: { name: "people/ana", role, title: "My space", workspace: "aaa" },
    answers: { read: (question: string) => all[question] ?? asking, watch: () => () => undefined, again: () => undefined },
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

const renderForm = (more: { role?: "manage" | "work" | "read"; startWith?: Source[]; startAi?: boolean; agents?: Agents } = {}): string => {
  const all: Record<string, Told> = {};
  if (more.agents) all[AGENTS] = fresh(more.agents);
  return wrap(<CreateSpaceForm startWith={more.startWith} startAi={more.startAi} />, all, more.role ?? "manage");
};

/// Scenario: create-a-space: Creating a space without AI is the default on the page
test("the page offers a name, files of any kind and Create space, with Start with AI off by default", () => {
  const html = renderForm();
  expect(html).toContain("data-create-space");
  expect(html).toContain("Create a space");
  expect(html).toContain("Name of the new space");
  expect(html).toContain("Add a folder…");
  expect(html).toContain("Add files…");
  expect(html).toContain("Start with AI");
  expect(html).toContain("Create space");
  // AI is a choice, not the default: no assistant and no instruction field stand there yet.
  expect(html).not.toContain("Which assistant?");
  expect(html).not.toContain("What should the assistant do?");
  // No key, account or setup wall on the plain path.
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("account");
  expect(html).not.toContain("Keep your key");
});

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

/// Scenario: create-a-space: An assistant can be chosen and told what the space is for
test("Start with AI asks which assistant and what it should do, and admin is chosen first", () => {
  const agents: Agents = { agents: [agent("admin", "Looks after this space."), agent("penna", "Writes the reports.")] as never };
  const html = renderForm({ startWith: folder, startAi: true, agents });
  expect(html).toContain("Which assistant?");
  expect(html).toContain("admin");
  expect(html).toContain("Looks after this space.");
  expect(html).toContain("penna");
  expect(html).toContain("What should the assistant do?");
  expect(html).toContain("placeholder=\"What is this space for?");
  // The one main button now begins the task, not the space.
  expect(html).toContain(">Start with AI</button>");
  expect(html).not.toContain(">Create space</button>");
  expect(html).toContain("The assistant gets a task with these files and writes a plan.");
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

const meta = (): BuildMeta => ({
  id: ID,
  name: "Tea shop",
  agent: "agents/admin",
  instruction: "Keep prices together and invoices under Suppliers.",
  files: [
    { path: "Suppliers/Suppliers.md", size: 20, sha256: "b".repeat(64), text: true, media: "text/markdown" },
    { path: "Tea notes/photo.png", size: 4, sha256: "a".repeat(64), text: false, media: "image/png" },
    { path: "Tea notes/Customers.md", size: 9, sha256: "c".repeat(64), text: true, media: "text/markdown" },
  ],
});

const validPlan = [
  "# Plan: Tea shop",
  "",
  "Tea for the shop, in two folders.",
  "",
  "## For the program",
  "",
  "```json",
  JSON.stringify({
    title: "Tea shop",
    purpose: "Tea for the shop.",
    pages: [
      { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
      { from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" },
      { key: "overview", title: "How it is arranged", text: "# How\n\nOne page." },
    ],
    left_out: [{ from: "Tea notes/Customers.md", why: "May hold private information" }],
  }),
  "```",
  "",
].join("\n");

const renderBuild = (more: { role?: "manage" | "work" | "read"; plan?: { markdown: string; version?: number }; brief?: boolean; tasks?: unknown } = {}): string => {
  const all: Record<string, Told> = {};
  if (more.brief !== false) all[pageReadOf(briefKey(ID))] = fresh({ version: 3, text: { markdown: briefText(meta()) } });
  if (more.plan) all[pageReadOf(planKey(ID))] = fresh({ version: more.plan.version ?? 1, text: { markdown: more.plan.markdown } });
  all[BUILD_TASKS] = fresh(more.tasks ?? { lines: [], total: 0, counts: {} });
  return wrap(<CreateSpace query={new URLSearchParams(`build=${ID}`)} />, all, more.role ?? "manage");
};

/// Scenario: create-a-space: Start with AI makes a task with the files as inputs
test("a build waits for the assistant's plan and says who is planning and how many files it has", () => {
  const html = renderBuild();
  expect(html).toContain(`data-create-build="${ID}"`);
  expect(html).toContain("admin is planning “Tea shop”…");
  expect(html).toContain("3 files");
  expect(html).toContain("Keep prices together and invoices under Suppliers.");
  expect(html).toContain("The assistant has a task with the files.");
  expect(html).toContain("Start over");
  expect(html).not.toContain("Create the space");
  expect(html).not.toContain("Your key");
});

/// Scenario: create-a-space: A readable plan shows what the space will hold
test("a plan shows its pages, their sources, a new page and what stays out, with the two answers", () => {
  const html = renderBuild({ plan: { markdown: validPlan } });
  expect(html).toContain("Plan for “Tea shop”");
  expect(html).toContain("Written by admin. Nothing is made until you press Create the space.");
  expect(html).toContain("Tea for the shop, in two folders.");
  expect(html).toContain("Suppliers");
  expect(html).toContain("from Suppliers/Suppliers.md");
  expect(html).toContain("from Tea notes/photo.png");
  expect(html).toContain("new page written by the assistant");
  expect(html).toContain("How it is arranged");
  expect(html).toContain("What stays out");
  expect(html).toContain("Tea notes/Customers.md");
  expect(html).toContain("May hold private information");
  expect(html).toContain("2 files to bring in, 1 new page written by the assistant.");
  expect(html).toContain("The assistant’s plan in its own words");
  expect(html).toContain("Create the space");
  expect(html).toContain("Ask for changes");
});

/// Scenario: create-a-space: A plan the app cannot use says why
test("a plan the app cannot use says why and offers no Create the space", () => {
  const html = renderBuild({ plan: { markdown: "# Plan\n\nJust words, no list." } });
  expect(html).toContain("The plan cannot be used yet");
  expect(html).toContain("no list for the app that it can read");
  expect(html).toContain("What the assistant wrote");
  expect(html).not.toContain("Create the space</button>");
  expect(html).not.toContain("Ask for changes");
});

test("a plan that names a file which is no input says so and offers no Create the space", () => {
  const bad = validPlan.replace("Suppliers/Suppliers.md", "Elsewhere/Notes.md");
  const html = renderBuild({ plan: { markdown: bad } });
  expect(html).toContain("The plan cannot be used yet");
  expect(html).toContain("Elsewhere/Notes.md");
  expect(html).not.toContain("Create the space</button>");
});

test("a task that is done without a plan says so", () => {
  const tasks = { lines: [{ scope: `space-builds/${ID}`, stage: "done", title: "Plan the new space “Tea shop”" }], total: 1, counts: {} } as unknown as Tasks;
  const html = renderBuild({ tasks });
  expect(html).toContain("The assistant finished without writing a plan");
  expect(html).toContain("Nothing was made.");
  expect(html).not.toContain("Create the space");
});

test("a done screen says what was made, what did not come in, and opens the new space", () => {
  const made: SpaceMade = { address: "new-address", name: "Tea shop", you: "people/ana", secret: "never-shown" };
  const html = wrap(
    <Finished
      made={made}
      result={{ pages: [{ title: "A" }, { title: "B" }, { title: "C" }], failed: [{ path: "page x", why: "That page could not be saved." }] }}
      link={(to) => ({ href: to, onOpen: () => undefined })}
    />,
    {},
  );
  expect(html).toContain("Made “Tea shop” with 3 pages");
  expect(html).toContain("href=\"/s/new-address/home\"");
  expect(html).toContain("page x");
  expect(html).toContain("That page could not be saved.");
  expect(html).not.toContain("never-shown");
  expect(html).toContain("Back to Home");
});

test("only someone who may manage sees a build", () => {
  const html = renderBuild({ role: "read" });
  expect(html).toContain("You may only read");
  expect(html).not.toContain("Create the space");
  expect(html).not.toContain("is planning");
});
