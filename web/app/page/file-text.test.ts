import { expect, test, vi } from "vitest";

import type { FileOpened } from "../../client/shapes.ts";
import { serverOf, storedFile } from "./file-text.tsx";

const heading = { type: "heading", attrs: { level: 1 }, content: [{ type: "text", text: "Scribe" }] };
const front = { type: "front", attrs: { text: "name: count" } };
const file = (more: Partial<FileOpened> = {}): FileOpened => ({ key: "agents/scribe", path: "AGENTS.md", version: 2, newest: 2, writes: true, links: {}, doc: { type: "doc", content: [heading] }, ...more });

test("a first heading that says the name again is left out, and any other one is shown", () => {
  expect(storedFile(file(), "scribe").title).toBe("Scribe");
  expect(storedFile(file({ doc: { type: "doc", content: [front, heading] } }), "scribe").title).toBe("Scribe");
  expect(storedFile(file(), "keeper").title).toBe("");
  expect(storedFile(file({ doc: { type: "doc", content: [] } }), "scribe").title).toBe("");
  // While nobody knows where the links lead, nothing is said of them.
  expect(storedFile(file({ links_unknown: true }), "scribe")).not.toHaveProperty("links");
});

/// Scenario: agents-as-pages: A person changes the handbook
test("what a person writes goes into that one file, on top of the version that they saw", async () => {
  const act = vi.fn(async () => ({ ...file({ version: 3, newest: 3 }), written: true, joined: false }));
  const fileAsStored = vi.fn(async () => file());
  const server = serverOf({ act, fileAsStored } as unknown as Parameters<typeof serverOf>[0], { of: "agents/scribe", path: "skills/count/SKILL.md" }, "count");
  expect((await server.save(2, [{ same: 0 }], "Another title")).version).toBe(3);
  expect(act).toHaveBeenCalledWith("/v1/do/page.file.save", { key: "agents/scribe", path: "skills/count/SKILL.md", saw: 2, left: [{ same: 0 }] }, expect.arrayContaining(["/api/page?key=agents%2Fscribe"]));
  await server.read();
  expect(fileAsStored).toHaveBeenCalledWith("agents/scribe", "skills/count/SKILL.md");
});
