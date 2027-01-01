import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { SPACES } from "../questions.ts";
import { cleanStartsTicked, createCleanSpaceAndCopy, importClean, scanSources } from "./clean.ts";
import { MOST_BYTES } from "./plan.ts";

type Body = { key?: string; title?: string; text?: string; name?: string };
type Call = { path: string; body: Body; touches?: readonly string[] };

const saver = () => {
  const calls: Call[] = [];
  return {
    calls,
    act: async (path: string, body: unknown) => {
      calls.push({ path, body: body as Body });
      return {};
    },
  };
};

/// Scenario: clean-space: Only Markdown notes are listed
test("sources list only ordinary Markdown notes and count the rest out", () => {
  const scan = scanSources([
    {
      id: "a",
      kind: "folder",
      name: "Tea notes",
      files: [
        { path: "Tea notes/Tea.md", size: 100 },
        { path: "Tea notes/photo.png", size: 100 },
        { path: "Tea notes/.hidden.md", size: 10 },
        { path: "Tea notes/node_modules/pkg/readme.md", size: 10 },
        { path: "Tea notes/Huge.md", size: MOST_BYTES + 1 },
      ],
    },
    {
      id: "b",
      kind: "files",
      name: "Individual files",
      files: [
        { path: "Pricing.md", size: 10 },
        { path: "Shop.md", size: 10 },
      ],
    },
  ]);
  expect(scan.sources.map(({ name, notes, leftOut }) => [name, notes.length, leftOut])).toEqual([
    ["Tea notes", 1, 4],
    ["Individual files", 2, 0],
  ]);
  expect(scan.notes.map(({ id }) => id)).toEqual(["a:Tea notes/Tea.md", "b:Pricing.md", "b:Shop.md"]);
  expect(scan.total).toBe(7);
  expect(scan.leftOut).toBe(4);
  expect(scan.tooMany).toBe(0);
});

/// Scenario: clean-space: Risky names start unticked
test("risky names are marked and start unticked", () => {
  const scan = scanSources([
    {
      id: "a",
      kind: "folder",
      name: "Tea notes",
      files: [
        { path: "Tea notes/Tea.md", size: 10 },
        { path: "Tea notes/Customers.md", size: 10 },
      ],
    },
  ]);
  expect(scan.notes.find(({ path }) => path.endsWith("Customers.md"))?.risky).toBe(true);
  expect(scan.notes.find(({ path }) => path.endsWith("Tea.md"))?.risky).toBe(false);
  expect([...cleanStartsTicked(scan)]).toEqual(["a:Tea notes/Tea.md"]);
});

/// Scenario: clean-space: A list over 500 notes is refused
test("a list over 500 notes together is refused", () => {
  const files = (prefix: string, count: number) => Array.from({ length: count }, (_, at) => ({ path: `${prefix}/${at}.md`, size: 1 }));
  const scan = scanSources([
    { id: "a", kind: "folder", name: "A", files: files("A", 300) },
    { id: "b", kind: "folder", name: "B", files: files("B", 201) },
  ]);
  expect(scan.notes).toEqual([]);
  expect(scan.tooMany).toBe(501);
});

/// Scenario: clean-space: Creating a clean space copies notes into their source folders
test("creating a clean space makes the space and copies notes into its source folders", async () => {
  const scan = scanSources([
    {
      id: "folder",
      kind: "folder",
      name: "Tea notes",
      files: [
        { path: "Tea notes/Tea.md", size: 10 },
        { path: "Tea notes/Shop/Evening.md", size: 10 },
        { path: "Tea notes/Customers.md", size: 10 },
      ],
    },
    {
      id: "files",
      kind: "files",
      name: "Individual files",
      files: [
        { path: "Pricing.md", size: 10 },
        { path: "photo.png", size: 10 },
      ],
    },
  ]);
  const texts: Record<string, string> = {
    "Tea notes/Tea.md": "# Tea\n\nSpring, Evening and Mint.",
    "Tea notes/Shop/Evening.md": "We open late on Fridays.",
    "Pricing.md": "# Pricing\n\nSpring tea is 2.10.",
  };
  const oldCalls: Call[] = [];
  const old = {
    act: async (path: string, body: unknown, touches?: readonly string[]) => {
      oldCalls.push({ path, body: body as Body, touches });
      return { address: "space2", name: "Tea shop", you: "people/ana", secret: "hidden" };
    },
  } as unknown as Pick<Space, "act">;
  const into = saver();
  let opened = "";
  const outcome = await createCleanSpaceAndCopy({
    space: old,
    name: "Tea shop",
    scan,
    chosen: [...cleanStartsTicked(scan)],
    read: async (note) => texts[note.path] ?? "",
    open: (address) => {
      opened = address;
      return into;
    },
  });
  expect(opened).toBe("space2");
  expect(outcome.made.name).toBe("Tea shop");
  expect(oldCalls.map(({ path }) => path)).toEqual(["/v1/spaces"]);
  expect(oldCalls[0]?.body).toEqual({ name: "Tea shop" });
  expect(oldCalls[0]?.touches).toContain(SPACES);
  expect(into.calls.every(({ path }) => path === "/v1/do/page.save")).toBe(true);
  expect(into.calls.map(({ body }) => body.key).sort()).toEqual(["pricing", "tea-notes/shop/evening", "tea-notes/tea"]);
  const byKey = new Map(into.calls.map(({ body }) => [body.key, body]));
  expect(byKey.get("tea-notes/tea")?.title).toBe("Tea");
  expect(byKey.get("tea-notes/shop/evening")?.title).toBe("Evening");
  expect(byKey.get("pricing")?.title).toBe("Pricing");
  expect(byKey.get("tea-notes/tea")?.text).toBe(texts["Tea notes/Tea.md"]);
  expect(byKey.get("pricing")?.text).toBe(texts["Pricing.md"]);
  expect(into.calls.some(({ body }) => body.key?.includes("customers"))).toBe(false);
});

/// Scenario: clean-space: A repeated source folder gets a number
test("a repeated source folder gets a number", async () => {
  const scan = scanSources([
    { id: "one", kind: "folder", name: "Tea notes", files: [{ path: "Tea notes/Tea.md", size: 10 }] },
    { id: "two", kind: "folder", name: "Tea notes", files: [{ path: "Tea notes/Suppliers.md", size: 10 }] },
  ]);
  const into = saver();
  const outcome = await importClean({
    act: into.act,
    scan,
    chosen: scan.notes.map(({ id }) => id),
    read: async (note) => `# ${note.path}`,
  });
  expect(outcome.pages.map(({ key }) => key).sort()).toEqual(["tea-notes-2/suppliers", "tea-notes/tea"]);
  expect(into.calls.map(({ body }) => body.key).sort()).toEqual(["tea-notes-2/suppliers", "tea-notes/tea"]);
});
