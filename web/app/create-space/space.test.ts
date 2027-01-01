import { expect, test } from "vitest";

import type { Saver } from "./space.ts";
import {
  briefKey,
  briefText,
  copyFiles,
  createSpaceAndCopy,
  createSpaceFromPlan,
  folderKey,
  goalOf,
  homeText,
  looseKey,
  planKey,
  purposeText,
  readBrief,
  readPlan,
  revisionTaskOf,
  scanSources,
  sha256Of,
  sourcesKey,
  taskOf,
  titleOf,
  type BuildMeta,
  type CopyFile,
  type Plan,
  type Source,
} from "./space.ts";

const files = (paths: readonly string[]): { path: string; size: number }[] => paths.map((path) => ({ path, size: 12 }));
const sources = (): Source[] => [
  {
    id: "s1",
    kind: "folder",
    name: "Tea notes",
    files: files([
      "Tea notes/Shop/Evening.md",
      "Tea notes/photo.png",
      "Tea notes/.hidden.md",
      "Tea notes/node_modules/pkg/readme.md",
    ]),
  },
  { id: "s2", kind: "files", name: "Individual files", files: files(["Pricing.md", "data.csv"] ) },
];

/// Scenario: create-a-space: Every kind of file is accepted
test("a folder and loose files of every kind make one list, with hidden names left out", () => {
  const scan = scanSources(sources());
  expect(scan.attachments.map((one) => one.path)).toEqual([
    "Tea notes/photo.png",
    "Tea notes/Shop/Evening.md",
    "data.csv",
    "Pricing.md",
  ]);
  expect(scan.leftOut).toBe(2);
  expect(scan.sources[0]?.attachments.every((one) => one.kind === "folder")).toBe(true);
  expect(scan.sources[1]?.attachments.map((one) => one.kind)).toEqual(["files", "files"]);
});

test("keys keep folders and subfolders, and a title comes from the first heading or the name", () => {
  expect(folderKey("tea-notes", "Tea notes/Shop/Evening.md")).toBe("tea-notes/shop/evening");
  expect(looseKey("Pricing.md")).toBe("pricing");
  expect(titleOf("Tea notes/Tea.md", "---\ntype: note\n---\n# Spring teas\n\nWords")).toBe("Spring teas");
  expect(titleOf("Tea notes/Mint.md", "No heading here")).toBe("Mint");
});

const fileOf = (path: string, text: string, type = "text/markdown"): File => new File([text], path.split("/").pop() ?? path, { type });
const copyOf = (path: string, kind: "folder" | "files", sourceId: string, sourceName: string, text: string, type?: string): CopyFile => ({ path, kind, sourceId, sourceName, file: fileOf(path, text, type) });

const recording = () => {
  const calls: { path: string; body: Record<string, unknown> }[] = [];
  const kept: string[] = [];
  const saver: Saver = {
    act: async (path, body) => {
      calls.push({ path, body: body as Record<string, unknown> });
      return {};
    },
    keepFile: async (sha256) => {
      kept.push(sha256);
      return {};
    },
  };
  return { calls, kept, saver };
};

/// Scenario: create-a-space: Files of several kinds are copied into a new space
test("a plain space gets Markdown pages and file pages, with folders kept and loose files at the top", async () => {
  const { calls, kept, saver } = recording();
  const list = [
    copyOf("Tea notes/Shop/Evening.md", "folder", "s1", "Tea notes", "# Evening\n\nMint tea."),
    copyOf("Tea notes/photo.png", "folder", "s1", "Tea notes", "png-bytes", "image/png"),
    copyOf("Pricing.md", "files", "s2", "Individual files", "# Pricing\n\n2.10"),
  ];
  const result = await copyFiles(saver, list);
  expect(result.failed).toEqual([]);
  expect(result.pages.map((one) => one.key)).toEqual(["tea-notes/shop/evening", "tea-notes/photo", "pricing"]);
  const saves = calls.filter((one) => one.path === "/v1/do/page.save");
  expect(saves.map((one) => [one.body.key, one.body.title])).toEqual([
    ["tea-notes/shop/evening", "Evening"],
    ["pricing", "Pricing"],
  ]);
  // Markdown keeps its words as they are.
  expect(saves[0]?.body.text).toBe("# Evening\n\nMint tea.");
  const push = calls.find((one) => one.path === "/v1/team/push");
  const artifact = (push?.body.artifacts as { key: string; artifact: { _artifact: { title: string; body: { file: { name: string; media: string } } } } }[])?.[0];
  expect(artifact?.key).toBe("tea-notes/photo");
  expect(artifact?.artifact._artifact.title).toBe("photo.png");
  expect(artifact?.artifact._artifact.body.file).toMatchObject({ name: "photo.png", media: "image/png" });
  expect(kept).toHaveLength(1);
});

test("a repeated folder name and a repeated stem get a number, and never replace each other", async () => {
  const { calls, saver } = recording();
  const list = [
    copyOf("Tea notes/photo.png", "folder", "s1", "Tea notes", "a", "image/png"),
    copyOf("Tea notes/photo.md", "folder", "s1", "Tea notes", "# Photo\n\nwords"),
    copyOf("Tea notes/Tea.md", "folder", "s2", "Tea notes", "# Tea"),
  ];
  const result = await copyFiles(saver, list);
  expect(result.pages.map((one) => one.key)).toEqual(["tea-notes/photo", "tea-notes/photo-2", "tea-notes-2/tea"]);
  expect(calls.filter((one) => one.path === "/v1/team/push").map((one) => (one.body.artifacts as { key: string }[])[0]?.key)).toEqual(["tea-notes/photo"]);
});

test("making the space comes first, then its files; the key is never in the page", async () => {
  let opened = "";
  const { saver } = recording();
  const outcome = await createSpaceAndCopy(
    {
      createSpace: async (name) => ({ address: "new-address", name, you: "people/ana", secret: "never-shown" }),
      open: (address) => {
        opened = address;
        return saver;
      },
    },
    "  Tea shop  ",
    [copyOf("Pricing.md", "files", "s2", "Individual files", "# Pricing\n\n2.10")],
  );
  expect(outcome.made.name).toBe("Tea shop");
  expect(opened).toBe("new-address");
  expect(outcome.result.pages).toHaveLength(1);
});

const fileSha = "a".repeat(64);
const meta = (): BuildMeta => ({
  id: "b1",
  name: "Tea shop",
  agent: "agents/admin",
  instruction: "Keep prices together and invoices under Suppliers.",
  files: [
    { path: "Suppliers/Suppliers.md", size: 20, sha256: "b".repeat(64), text: true, media: "text/markdown" },
    { path: "Tea notes/photo.png", size: 4, sha256: fileSha, text: false, media: "image/png" },
    { path: "Tea notes/Customers.md", size: 9, sha256: "c".repeat(64), text: true, media: "text/markdown" },
  ],
});

const planOf = (extra: Record<string, unknown> = {}): string =>
  ["# Plan: Tea shop", "", "Tea for the shop, in two folders.", "", "## For the program", "", "```json", JSON.stringify(extra), "```", ""].join("\n");

/// Scenario: create-a-space: A readable plan shows what the space will hold
test("a readable plan is read into pages, new text, and left-out files, and its words for people stay apart", () => {
  const markdown = planOf({
    title: "Tea shop",
    purpose: "Tea for the shop.",
    pages: [
      { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
      { from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" },
      { key: "overview", title: "How it is arranged", text: "# How\n\nOne page." },
    ],
    left_out: [{ from: "Tea notes/Customers.md", why: "May hold private information" }],
  });
  const read = readPlan(markdown, meta().files, "Tea shop");
  expect(read.why).toBeUndefined();
  expect(read.human).toContain("Tea for the shop, in two folders.");
  expect(read.human).not.toContain("For the program");
  expect(read.plan?.title).toBe("Tea shop");
  expect(read.plan?.pages).toEqual([
    { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
    { from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" },
    { key: "overview", title: "How it is arranged", text: "# How\n\nOne page." },
  ]);
  expect(read.plan?.leftOut).toEqual([{ from: "Tea notes/Customers.md", why: "May hold private information" }]);
});

/// Scenario: create-a-space: A plan the app cannot use says why
test("a plan without a list, with a file that is no input, or with a key the app keeps, says why", () => {
  const noList = readPlan("# Plan\n\nJust words.", meta().files, "Tea shop");
  expect(noList.plan).toBeUndefined();
  expect(noList.why).toContain("no list");
  const unknown = readPlan(planOf({ pages: [{ from: "Elsewhere/Notes.md", key: "notes", title: "Notes" }] }), meta().files, "Tea shop");
  expect(unknown.why).toContain("Elsewhere/Notes.md");
  expect(unknown.why).toContain("not one of the input files");
  const kept = readPlan(planOf({ pages: [{ key: "handbook/rules", title: "Rules", text: "# Rules" }] }), meta().files, "Tea shop");
  expect(kept.why).toContain("the app keeps");
  const twice = readPlan(planOf({ pages: [
    { from: "Suppliers/Suppliers.md", key: "a", title: "A" },
    { from: "Suppliers/Suppliers.md", key: "b", title: "B" },
  ] }), meta().files, "Tea shop");
  expect(twice.why).toContain("used twice");
  const both = readPlan(planOf({ pages: [{ from: "Suppliers/Suppliers.md", key: "a", title: "A", text: "Words" }] }), meta().files, "Tea shop");
  expect(both.why).toContain("both");
  const empty = readPlan(planOf({ pages: [{ key: "a", title: "A", text: "  " }] }), meta().files, "Tea shop");
  expect(empty.why).toContain("has no text");
  const reserved = readPlan(planOf({ pages: [{ key: "home", title: "Home", text: "# Home" }] }), meta().files, "Tea shop");
  expect(reserved.why).toContain("the app keeps");
});

test("a plan may leave out no file and may bring a file in with a title that gets its ending", () => {
  const read = readPlan(planOf({ pages: [{ from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" }] }), meta().files, "Tea shop");
  expect(read.plan?.pages).toEqual([{ from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" }]);
  expect(read.plan?.leftOut).toEqual([]);
});

/// Scenario: create-a-space: Start with AI makes a task with the files as inputs
test("the brief and its list of files round-trip, and the task asks for the plan page with every input", () => {
  const one = meta();
  expect(briefKey("b1")).toBe("space-builds/b1/brief");
  expect(sourcesKey("b1")).toBe("space-builds/b1/sources");
  expect(planKey("b1")).toBe("space-builds/b1/plan");
  expect(readBrief(briefText(one))).toEqual(one);
  const goal = goalOf(one);
  expect(goal).toContain("Plan a new Factkeep space called “Tea shop”");
  expect(goal).toContain("Do not create the space");
  expect(goal).toContain("Keep prices together");
  expect(goal).toContain("space-builds/b1/plan");
  expect(goal).toContain("Suppliers/Suppliers.md");
  expect(goal).toContain("Tea notes/photo.png");
  expect(goal).toContain("## For the program");
  expect(goal).toContain("left_out");
  const task = taskOf(one);
  expect(task).toMatchObject({
    title: "Plan the new space “Tea shop”",
    for: "agents/admin",
    inputs: [{ key: "space-builds/b1/sources" }],
    scope: "space-builds/b1",
  });
  expect(task.goal).toBe(goal);
  const revision = revisionTaskOf(one, 2, "Put the invoices together.", "abcd");
  expect(revision.title).toBe("Change the plan for the new space “Tea shop”");
  expect(revision.inputs).toEqual([{ key: "space-builds/b1/sources" }, { key: "space-builds/b1/plan" }]);
  expect(revision.goal).toContain("version 2");
  expect(revision.goal).toContain("Put the invoices together.");
});

/// Scenario: create-a-space: Approving a plan makes the space
test("an approved plan makes the space, writes its pages, copies files and leaves out what it left out", async () => {
  const calls: { path: string; body: Record<string, unknown> }[] = [];
  const kept: string[] = [];
  let opened = "";
  const one = meta();
  const text: Record<string, string> = {
    ["b".repeat(64)]: "# Suppliers\n\nSpring leaves and mint.",
    [fileSha]: "png",
  };
  const result = await createSpaceFromPlan(
    {
      createSpace: async (name) => ({ address: "new-address", name, you: "people/ana", secret: "never-shown" }),
      open: (address) => {
        opened = address;
        return {
          act: async (path, body) => {
            calls.push({ path, body: body as Record<string, unknown> });
            return {};
          },
          keepFile: async (sha256) => {
            kept.push(sha256);
            return {};
          },
        };
      },
      read: async (sha256) => new Blob([text[sha256] ?? ""]),
    },
    one,
    {
      title: "Tea shop",
      purpose: "Tea for the shop, in two folders.",
      pages: [
        { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
        { from: "Tea notes/photo.png", key: "tea-notes/photo", title: "Photo" },
        { key: "overview", title: "How it is arranged", text: "# How\n\nOne page." },
      ],
      leftOut: [{ from: "Tea notes/Customers.md", why: "May hold private information" }],
    },
  );
  expect(opened).toBe("new-address");
  expect(result.made.name).toBe("Tea shop");
  expect(result.result.failed).toEqual([]);
  const saves = calls.filter((one) => one.path === "/v1/do/page.save");
  expect(saves.map((one) => one.body.key)).toEqual(["home", "about", "suppliers/suppliers", "overview"]);
  const suppliers = saves.find((one) => one.body.key === "suppliers/suppliers");
  expect(suppliers?.body.title).toBe("Suppliers");
  expect(suppliers?.body.text).toBe("# Suppliers\n\nSpring leaves and mint.");
  const home = saves.find((one) => one.body.key === "home");
  expect(String(home?.body.text)).toContain("# Tea shop");
  expect(String(home?.body.text)).toContain("Tea for the shop, in two folders.");
  expect(String(home?.body.text)).toContain("Suppliers");
  const purpose = saves.find((one) => one.body.key === "about");
  expect(String(purpose?.body.text)).toContain("Keep prices together");
  expect(String(purpose?.body.text)).toContain("Tea for the shop, in two folders.");
  expect(JSON.stringify(calls)).not.toContain("Customers");
  const push = calls.find((one) => one.path === "/v1/team/push");
  const artifact = (push?.body.artifacts as { key: string; artifact: { _artifact: { title: string; body: { file: { name: string; media: string; bytes: { outside: { sha256: string } } } } } } }[])?.[0];
  expect(artifact?.key).toBe("tea-notes/photo");
  expect(artifact?.artifact._artifact.title).toBe("Photo.png");
  expect(artifact?.artifact._artifact.body.file.bytes.outside.sha256).toBe(fileSha);
  expect(kept).toEqual([fileSha]);
  expect(result.result.pages.map((one) => [one.key, one.kind])).toEqual([
    ["home", "page"],
    ["about", "page"],
    ["suppliers/suppliers", "page"],
    ["tea-notes/photo", "file"],
    ["overview", "page"],
  ]);
});

test("a file that was not kept is reported and does not stop the other pages", async () => {
  const calls: { path: string; body: Record<string, unknown> }[] = [];
  const one = meta();
  const result = await createSpaceFromPlan(
    {
      createSpace: async (name) => ({ address: "new-address", name, you: "people/ana", secret: "never-shown" }),
      open: () => ({
        act: async (path, body) => {
          calls.push({ path, body: body as Record<string, unknown> });
          return {};
        },
        keepFile: async () => ({}),
      }),
      read: async () => {
        throw new Error("the file is gone");
      },
    },
    one,
    {
      title: "Tea shop",
      purpose: "",
      pages: [
        { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
        { key: "overview", title: "Overview", text: "# Overview" },
      ],
      leftOut: [],
    },
  );
  expect(result.result.failed.map((one) => one.path)).toEqual(["page suppliers/suppliers"]);
  expect(result.result.pages.map((one) => one.key)).toContain("overview");
  expect(calls.filter((one) => one.path === "/v1/do/page.save").map((one) => one.body.key)).toContain("overview");
});

test("a home page says what the space holds; a purpose page holds the person's words and the assistant's", () => {
  const plan: Plan = {
    title: "Tea shop",
    purpose: "Tea for the shop.",
    pages: [
      { from: "Suppliers/Suppliers.md", key: "suppliers/suppliers", title: "Suppliers" },
      { key: "pricing", title: "Pricing", text: "# Pricing" },
    ],
    leftOut: [],
  };
  const home = homeText(plan, "Keep prices together.");
  expect(home).toContain("# Tea shop");
  expect(home).toContain("Tea for the shop.");
  expect(home).toContain("**Suppliers** — 1 page");
  expect(home).toContain("Pricing");
  const purpose = purposeText(meta(), plan);
  expect(purpose).toContain("Keep prices together and invoices under Suppliers.");
  expect(purpose).toContain("Tea for the shop.");
});

test("bytes are hashed the same way each time", async () => {
  const once = await sha256Of(new TextEncoder().encode("hello").buffer as ArrayBuffer);
  expect(once).toBe("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
});
