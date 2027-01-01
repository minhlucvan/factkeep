import { expect, test } from "vitest";

import { prepareOnboarding } from "./build.ts";
import { onboardingText, sourcesKey, type Saver } from "./space.ts";

const file = (text: string, name: string, type = "text/markdown") => new File([text], name, { type });

const recording = () => {
  const events: string[] = [];
  const calls: { path: string; body: Record<string, unknown> }[] = [];
  const kept: string[] = [];
  const made: string[] = [];
  const opened: string[] = [];
  const io = {
    makeSpace: async (name: string) => {
      events.push("space");
      made.push(name);
      return { address: "new-address", name, you: "people/ana", secret: "never-shown" };
    },
    open: (address: string): Saver => {
      events.push("open");
      opened.push(address);
      return {
        act: async (path, body) => {
          events.push(path);
          calls.push({ path, body: body as Record<string, unknown> });
          if (path === "/v1/do/job.begin") return { task: "sys/tasks/t1", version: 1, page: { key: "set-up-this-space", version: 1 } };
          return {};
        },
        keepFile: async (sha256) => {
          events.push("keep");
          kept.push(sha256);
          return {};
        },
      };
    },
  };
  return { events, calls, kept, made, opened, io };
};

/// Scenario: create-a-space: Start with AI creates the space first with an onboarding task
test("the space is made first, the files are kept in it, and then a real task page is begun", async () => {
  const { events, calls, kept, made, opened, io } = recording();
  const picked = [
    { path: "Pricing.md", file: file("# Pricing\n\n2.10", "Pricing.md") },
    { path: "Suppliers/Suppliers.md", file: file("# Suppliers\n\nA farm.", "Suppliers.md") },
  ];
  const outcome = await prepareOnboarding(io, { id: "b1", name: "  Tea shop  ", instruction: "Keep prices at the top.", picked });
  expect(made).toEqual(["Tea shop"]);
  expect(opened).toEqual(["new-address"]);
  expect(outcome).toEqual({ made: { address: "new-address", name: "Tea shop", you: "people/ana", secret: "never-shown" }, page: "set-up-this-space" });
  // The space comes first; every write after it is in the new space.
  expect(events.slice(0, 2)).toEqual(["space", "open"]);
  expect(events.filter((one) => one === "keep")).toHaveLength(2);
  expect(kept).toHaveLength(2);
  // The files are one folder artifact in a hidden build area of the new space.
  const push = calls.find((one) => one.path === "/v1/team/push");
  const artifact = (push?.body.artifacts as { key: string; artifact: { _artifact: { body: { folder: Record<string, { sha256: string; size: number }> } } } }[])?.[0];
  expect(artifact?.key).toBe(sourcesKey("b1"));
  expect(artifact?.key).toBe("space-builds/b1/sources");
  expect(Object.keys(artifact?.artifact._artifact.body.folder ?? {})).toEqual(["Pricing.md", "Suppliers/Suppliers.md"]);
  expect(artifact?.artifact._artifact.body.folder["Pricing.md"]?.size).toBe(15);
  // A real task page: plan first, not handed over, the files as its inputs, for the new space's admin.
  const begun = calls.find((one) => one.path === "/v1/do/job.begin")?.body;
  expect(begun).toMatchObject({
    title: "Set up this space",
    writing: true,
    plan: true,
    inputs: ["space-builds/b1/sources"],
  });
  const text = onboardingText({
    name: "Tea shop",
    instruction: "Keep prices at the top.",
    files: [{ path: "Pricing.md", size: 15 }, { path: "Suppliers/Suppliers.md", size: 20 }],
  });
  expect(begun?.text).toBe(text);
  const change = calls.find((one) => one.path === "/v1/do/task.change")?.body;
  expect(change).toEqual({ task: "sys/tasks/t1", saw: 1, for: "agents/admin" });
  // The app does not hand it over or approve a plan: that is the person's tap in the normal task flow.
  expect(calls.some((one) => ["/v1/do/task.give", "/v1/do/plan.start", "/v1/do/task.claim"].includes(one.path))).toBe(false);
});

/// Scenario: create-a-space: The onboarding task waits for the person to hand it over
test("a task that could not be made with a page is reported and nothing is handed over", async () => {
  const { calls, io } = recording();
  const failing = {
    ...io,
    open: (address: string): Saver => ({
      ...io.open(address),
      act: async (path, body) => {
        calls.push({ path, body: body as Record<string, unknown> });
        if (path === "/v1/do/job.begin") return { task: "sys/tasks/t1", version: 1 };
        return {};
      },
    }),
  };
  await expect(prepareOnboarding(failing, { id: "b2", name: "Tea shop", instruction: "x", picked: [] })).rejects.toThrow("without a page of its own");
  expect(calls.some((one) => one.path === "/v1/do/task.give")).toBe(false);
});
