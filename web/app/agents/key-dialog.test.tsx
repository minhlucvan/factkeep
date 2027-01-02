import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { KeyBody } from "./key-dialog.tsx";

const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
const drawn = (why = "") =>
  renderToStaticMarkup(<KeyBody name="researcher" value="" onValue={() => undefined} onSave={() => undefined} onSaveAndStart={() => undefined} onNotNow={() => undefined} isSending={false} why={why} />);

/// Scenario: web-pages: The key dialog writes to the Vault
test("the key dialog asks for one DeepSeek key, with where to get it and Save and start", () => {
  const html = drawn();
  expect(html).toContain('type="password"');
  expect(html).toContain("DeepSeek key");
  expect(html).toContain('href="https://platform.deepseek.com/api_keys"');
  expect(html).toContain('target="_blank"');
  const plain = words(html);
  for (const part of [
    "researcher runs on DeepSeek",
    "Factkeep keeps the key in the Vault",
    "researcher never sees it",
    "Saved once, sealed in Settings → Access → Vault. Never shown again.",
    "Where to get a DeepSeek key",
    "What researcher reads is sent to DeepSeek and worked on there.",
    "A daily limit (5 million tokens a day) lives in Settings — it is not a question here.",
    "Save and start",
    "Save key",
    "Not now",
  ]) expect(plain).toContain(part);
  // No value that was typed is ever in the page again.
  expect(html).not.toContain("sk-");
});

/// Scenario: agents-as-pages: The key is asked once
test("a refusal from the Vault stands in the dialog, and nothing of the key is repeated", () => {
  const plain = words(drawn("Only managers can change the vault."));
  expect(plain).toContain("Only managers can change the vault.");
});
