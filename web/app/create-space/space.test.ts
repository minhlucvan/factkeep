import { expect, test } from "vitest";

import type { Saver } from "./space.ts";
import {
  CLAUDE_AGENT,
  CLAUDE_PROGRAMS,
  DEFAULT_PROMPT,
  ONBOARDING_AGENT,
  ONBOARDING_TITLE,
  claudeFiles,
  copyFiles,
  createSpaceAndCopy,
  folderKey,
  forAgent,
  looseKey,
  onboardingJob,
  onboardingText,
  planFirst,
  promptOf,
  scanSources,
  sha256Of,
  sourcesKey,
  titleOf,
  type CopyFile,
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
  { id: "s2", kind: "files", name: "Individual files", files: files(["Pricing.md", "data.csv"]) },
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
  // The plain way makes no task.
  expect(calls.some((one) => one.path === "/v1/do/job.begin" || one.path === "/v1/do/task.give")).toBe(false);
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

/// Scenario: create-a-space: An empty prompt means the default prompt
test("an empty prompt is the default prompt, and the task says what the person wants and what they brought", () => {
  expect(DEFAULT_PROMPT).toBe("Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.");
  expect(promptOf("")).toBe(DEFAULT_PROMPT);
  expect(promptOf("   ")).toBe(DEFAULT_PROMPT);
  expect(promptOf("  Keep prices together.  ")).toBe("Keep prices together.");
  const text = onboardingText({
    name: "Tea shop",
    instruction: "Keep prices together.",
    files: [
      { path: "Suppliers/Suppliers.md", size: 20 },
      { path: "Tea notes/photo.png", size: 4 },
    ],
  });
  expect(text).toContain("# Set up this space");
  expect(text).toContain("onboarding task for the new space “Tea shop”");
  expect(text).toContain("Keep prices together.");
  expect(text).toContain("`Suppliers/Suppliers.md` (20 bytes)");
  expect(text).toContain("`Tea notes/photo.png` (4 bytes)");
  expect(text).toContain("They are the inputs of this task.");
  expect(text).toContain("Plan first.");
  expect(text).toContain("Name where each step writes, including every folder and page from the top");
  expect(text).toContain("Do not write any page yet.");
  expect(text).toContain("After I approve the plan, build the space in this space");
  expect(text).toContain("What this space is for");
  // Cleared: the default prompt is the “What I want”, not the old fallback.
  const empty = onboardingText({ name: "Quiet", instruction: "", files: [] });
  expect(empty).toContain(`## What I want\n\n${DEFAULT_PROMPT}`);
  expect(empty).not.toContain("Arrange these files into a clear, calm space of their own.");
  expect(empty).toContain("No files. Make the space from what I said above.");
});

test("the job that is made is a task page of its own, plan first, with the files as its inputs", () => {
  const text = onboardingText({ name: "Tea shop", instruction: "Keep prices.", files: [{ path: "Pricing.md", size: 6 }] });
  const job = onboardingJob("b1", text);
  expect(ONBOARDING_TITLE).toBe("Set up this space");
  expect(job).toEqual({ title: "Set up this space", text, writing: true, plan: true, inputs: ["space-builds/b1/sources"] });
  expect(job.inputs[0]).toBe(sourcesKey("b1"));
  expect(forAgent("sys/tasks/t1", 2, ONBOARDING_AGENT)).toEqual({ task: "sys/tasks/t1", saw: 2, for: "agents/admin" });
  expect(forAgent("sys/tasks/t1", 2, CLAUDE_AGENT)).toEqual({ task: "sys/tasks/t1", saw: 2, for: "agents/claude" });
  expect(planFirst("sys/tasks/t1", 1)).toEqual({ task: "sys/tasks/t1", saw: 1, plan: true });
  expect(ONBOARDING_AGENT).toBe("agents/admin");
  expect(CLAUDE_AGENT).toBe("agents/claude");
});

test("the fixed Claude agent is a window agent with a short handbook and the chosen program", async () => {
  expect(CLAUDE_PROGRAMS).toEqual(["claude-code", "cowork"]);
  const files = claudeFiles("claude-code");
  const handbook = files.find((one) => one.path === "AGENTS.md")?.file;
  const seat = files.find((one) => one.path === "agent.toml")?.file;
  const words = await handbook!.text();
  expect(words.startsWith("# Claude\n")).toBe(true);
  const rules = await seat!.text();
  expect(rules).toContain('place = "writes"');
  expect(rules).toContain("window = true");
  expect(rules).not.toContain("runs =");
  expect(words).not.toContain("sk-");
  expect(words).not.toMatch(/\bfk_/);
});

test("bytes are hashed the same way each time", async () => {
  const once = await sha256Of(new TextEncoder().encode("hello").buffer as ArrayBuffer);
  expect(once).toBe("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
});
