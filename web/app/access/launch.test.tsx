import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { LaunchPreview } from "../../client/shapes.ts";
import { LaunchBody, OpenWithAgent } from "./launch.tsx";

const preview = (over: Partial<LaunchPreview> = {}): LaunchPreview => ({
  agent: "agents/researcher",
  name: "researcher",
  program: "claude",
  program_name: "Claude Code",
  command: "factkeep launch researcher -- claude",
  env: [
    { name: "ANTHROPIC_BASE_URL", about: "The Factkeep router for this agent" },
    { name: "ANTHROPIC_AUTH_TOKEN", about: "A key for this agent, not a provider key" },
    { name: "GITHUB_TOKEN", about: "GitHub service token" },
    { name: "SHOP_DB", about: "Secret" },
  ],
  may_open: false,
  why: "Run factkeep launch on this Mac in Terminal.",
  ...over,
});
const drawn = (one: LaunchPreview = preview(), status = "") => renderToStaticMarkup(<LaunchBody preview={one} status={status} onCopy={() => undefined} onCancel={() => undefined} />);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

/// Scenario: agent-profiles: A preview has no values
test("the dialog shows the names, the warning and the command, and no value at all", () => {
  const html = drawn();
  const plain = words(html);
  for (const part of ["A new terminal window starts with these settings. Nothing is typed, and no provider key is shown.", "ANTHROPIC_BASE_URL", "The Factkeep router for this agent", "ANTHROPIC_AUTH_TOKEN", "A key for this agent, not a provider key", "GITHUB_TOKEN", "GitHub service token", "SHOP_DB", "Secret", "factkeep launch researcher -- claude", "The command carries no secret", "Run factkeep launch on this Mac in Terminal.", "Copy command", "Cancel"]) expect(plain).toContain(part);
  expect(html).toContain("factkeep launch researcher -- claude");
  expect(html).not.toContain("fka_");
  expect(html).not.toContain("value=");
  expect(plain.toLowerCase()).not.toContain("profile");
});

/// Scenario: agent-profiles: The launch warning says the wall is not there
test("the warning says the window agent is outside the wall and that provider keys stay in Factkeep", () => {
  const plain = words(drawn());
  expect(plain).toContain("Claude Code runs outside Factkeep’s wall, so it can read these environment values and reach the network.");
  expect(plain).toContain("The provider keys stay in Factkeep: the router adds them to its model calls.");
  const codex = words(drawn(preview({ program: "codex", program_name: "Codex", command: "factkeep launch researcher -- codex" })));
  expect(codex).toContain("Codex runs outside Factkeep’s wall");
  expect(codex).toContain("factkeep launch researcher -- codex");
});

test("the Open button is shown only when the app may open a terminal; otherwise Copy command is the one press", () => {
  const copy = drawn();
  expect(words(copy)).not.toContain("Open Claude Code");
  expect(copy).toMatch(/<button type="button" class="button main">Copy command<\/button>/);
  const open = drawn(preview({ may_open: true, why: undefined }));
  expect(words(open)).toContain("Open Claude Code");
  // Without something to open it with, the Open button stays off; this pass never opens a terminal from the page.
  expect(open).toContain("disabled=\"\"");
  expect(open).toContain(">Open Claude Code</button>");
});

test("the copied command says what happened, and a failed copy asks a person to select it", () => {
  expect(words(drawn(preview(), "The command is copied. Run it in Terminal on this Mac."))).toContain("The command is copied. Run it in Terminal on this Mac.");
  expect(words(drawn(preview(), "The browser did not allow it. Select the command above and copy it yourself."))).toContain("The browser did not allow it. Select the command above and copy it yourself.");
});

/// Scenario: agent-profiles: A window launch env carries the agent token, not the provider key
test("one press beside an agent offers to open Claude Code or Codex with it", () => {
  const html = renderToStaticMarkup(<OpenWithAgent agent="agents/researcher" program="claude" />);
  const plain = words(html);
  expect(plain).toContain("Open Claude Code");
  expect(plain).not.toContain("with ");
  expect(renderToStaticMarkup(<OpenWithAgent agent="agents/researcher" program="codex" kind="line" />)).toContain("Open Codex");
});
