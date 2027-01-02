import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import { copyPrompt, PromptBody, type PromptShown } from "./prompt-dialog.tsx";

const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
const shown = (more: Partial<PromptShown> = {}): PromptShown => ({
  text: "Join the space “Tea” as researcher. Take the task “Set up this space”.",
  program: "claude-code",
  desktop: false,
  opened: false,
  ...more,
});
const drawn = (more: Partial<PromptShown> = {}, onAgain?: () => void) => renderToStaticMarkup(<PromptBody shown={shown(more)} onClose={() => undefined} {...(onAgain && { onAgain })} />);

/// Scenario: agents-as-pages: The prompt is copied in a browser
test("a browser shows the prompt with Copy prompt, and says where what it reads goes", () => {
  const html = drawn();
  expect(html).toContain('role="group"');
  expect(html).toContain("Join the space “Tea” as researcher.");
  const plain = words(html);
  for (const part of ["Copy prompt", "Copy the prompt, then paste it into Claude Code.", "Claude works while its window is open.", "What it reads goes to Claude’s maker, not to DeepSeek.", "Close"]) expect(plain).toContain(part);
  expect(html.toLowerCase()).not.toContain("password");
  expect(plain.toLowerCase()).not.toContain("profile");
});

/// Scenario: web-pages: The prompt dialog copies the prompt
test("a failure to copy selects the prompt text, and a refusal keeps the prompt with Copy prompt", async () => {
  const select = vi.fn();
  const copy = await copyPrompt(shown().text, () => Promise.reject(new Error("denied")), select);
  expect(select).toHaveBeenCalledOnce();
  expect(copy).toContain("selected");
  const ok = await copyPrompt(shown().text, () => Promise.resolve(), select);
  expect(ok).toContain("copied");
});

/// Scenario: agents-as-pages: A Claude agent that cannot be opened
test("a failed open keeps its plain sentence beside the prompt and lets a person try again", () => {
  const html = drawn({ desktop: true, opened: false, failed: "Claude Code is not installed on this Mac. Install it and try again." }, () => undefined);
  const plain = words(html);
  expect(plain).toContain("Claude Code is not installed on this Mac. Install it and try again.");
  expect(plain).toContain("Copy prompt");
  expect(plain).toContain("Try again");
  expect(plain).toContain("Join the space “Tea” as researcher.");
});

test("the dialog of a desktop app says that the app opens the program with the prompt", () => {
  expect(words(drawn({ desktop: true, opened: true }))).toContain("Claude Code on this Mac opens with this prompt. You can also copy it.");
  const cowork = words(drawn({ program: "cowork", desktop: false }));
  expect(cowork).toContain("Copy the prompt, then paste it into Claude Cowork.");
  expect(cowork).toContain("What it reads goes to Claude’s maker, not to DeepSeek.");
  const codex = words(drawn({ program: "codex", desktop: false }));
  expect(codex).toContain("Copy the prompt, then paste it into Codex.");
  expect(codex).toContain("What it reads goes to Codex’s maker, not to DeepSeek.");
});
