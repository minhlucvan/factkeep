import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { placesIn } from "../questions.ts";
import { MOST_BYTES, importNotes, prefixFor, scanOf, startsTicked } from "./plan.ts";

type Asked = { path: string; body: { key: string; title: string; text: string }; touches: readonly string[] };

const recorder = () => {
  const calls: Asked[] = [];
  const space = {
    act: async (path: string, body: unknown, touches: readonly string[]) => {
      const ask = body as { key: string; title: string; text: string };
      calls.push({ path, body: ask, touches });
      return { key: ask.key };
    },
  } as unknown as Pick<Space, "act">;
  return { calls, space };
};

/// Scenario: notes-import: Only Markdown notes are listed
test("only ordinary Markdown notes are listed and the rest counted out", () => {
  const scan = scanOf([
    { path: "Tea notes/Spring.md", size: 300 },
    { path: "Tea notes/Shop/Evening.markdown", size: 200 },
    { path: "Tea notes/photo.png", size: 100 },
    { path: "Tea notes/.hidden.md", size: 100 },
    { path: "Tea notes/node_modules/pkg/readme.md", size: 100 },
    { path: "Tea notes/Huge.md", size: MOST_BYTES + 1 },
  ]);
  expect(scan.source).toBe("Tea notes");
  expect(scan.notes.map(({ path }) => path)).toEqual(["Tea notes/Shop/Evening.markdown", "Tea notes/Spring.md"]);
  expect(scan.total).toBe(6);
  expect(scan.leftOut).toBe(4);
  expect(scan.tooMany).toBe(0);
});

/// Scenario: notes-import: Risky names start unticked
test("risky names are marked and start unticked", () => {
  const scan = scanOf([
    { path: "Tea notes/Tea.md", size: 10 },
    { path: "Tea notes/Customers.md", size: 10 },
  ]);
  expect(scan.notes.find(({ path }) => path.endsWith("Customers.md"))?.risky).toBe(true);
  expect(scan.notes.find(({ path }) => path.endsWith("Tea.md"))?.risky).toBe(false);
  expect([...startsTicked(scan)]).toEqual(["Tea notes/Tea.md"]);
});

/// Scenario: notes-import: Bringing notes in creates ordinary pages under the source folder
test("bringing notes in creates ordinary pages under the source folder", async () => {
  const scan = scanOf([
    { path: "Tea notes/Tea.md", size: 10 },
    { path: "Tea notes/Shop/Evening.md", size: 10 },
    { path: "Tea notes/Mint.md", size: 10 },
  ]);
  const texts: Record<string, string> = {
    "Tea notes/Tea.md": "# Tea\n\nSpring, Evening and Mint.",
    "Tea notes/Shop/Evening.md": "We open late on Fridays.",
    "Tea notes/Mint.md": "---\nkind: note\n---\n# Mint\n\nA cool finish.",
  };
  const { calls, space } = recorder();
  const result = await importNotes({
    space,
    scan,
    chosen: scan.notes.map(({ path }) => path),
    existing: [],
    read: async (path) => texts[path] ?? "",
  });
  expect(result.failed).toEqual([]);
  expect(result.prefix).toBe("tea-notes");
  expect(result.pages.map(({ key }) => key).sort()).toEqual(["tea-notes/mint", "tea-notes/shop/evening", "tea-notes/tea"]);
  expect(calls.every(({ path }) => path === "/v1/do/page.save")).toBe(true);
  const byKey = new Map(calls.map(({ body }) => [body.key, body]));
  expect(byKey.get("tea-notes/tea")?.title).toBe("Tea");
  expect(byKey.get("tea-notes/shop/evening")?.title).toBe("Evening");
  expect(byKey.get("tea-notes/mint")?.title).toBe("Mint");
  expect(byKey.get("tea-notes/mint")?.text).toBe(texts["Tea notes/Mint.md"]);
  expect(calls[0]?.touches).toContain(placesIn(""));
  expect(calls[0]?.touches).toContain(placesIn("tea-notes"));
});

/// Scenario: notes-import: A taken source name gets a new folder
test("a taken source name gets a new folder", async () => {
  expect(prefixFor("Tea notes", ["tea-notes"])).toBe("tea-notes-2");
  expect(prefixFor("Tea notes", ["tea-notes", "tea-notes-2"])).toBe("tea-notes-3");
  expect(prefixFor("agents", [])).toBe("agents-2");
  const scan = scanOf([{ path: "Tea notes/Tea.md", size: 10 }]);
  const { calls, space } = recorder();
  const result = await importNotes({
    space,
    scan,
    chosen: ["Tea notes/Tea.md"],
    existing: ["tea-notes"],
    read: async () => "# Tea",
  });
  expect(result.prefix).toBe("tea-notes-2");
  expect(result.pages.map(({ key }) => key)).toEqual(["tea-notes-2/tea"]);
  expect(calls.map(({ body }) => body.key)).toEqual(["tea-notes-2/tea"]);
});

test("a folder over the note limit is refused, not cut down", () => {
  const scan = scanOf(Array.from({ length: 501 }, (_, at) => ({ path: `Notes/${at}.md`, size: 1 })));
  expect(scan.notes).toEqual([]);
  expect(scan.tooMany).toBe(501);
});
