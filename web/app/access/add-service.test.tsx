import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Recipe, VaultEntry, VaultView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { ServiceForm } from "./add-service.tsx";
import { SpaceContext, TellingContext, type Telling } from "../using.tsx";

const recipe = (over: Partial<Recipe> & Pick<Recipe, "key" | "name" | "kind">): Recipe => ({ about: "About this one.", ...over });
const deepseek = recipe({ key: "deepseek", name: "DeepSeek", kind: "model", about: "Models from DeepSeek.", protocol: "anthropic", base_url: "https://api.deepseek.com/anthropic", models: ["deepseek-flash"], get_at: "https://platform.deepseek.com/api_keys" });
const github = recipe({ key: "github", name: "GitHub", kind: "service", about: "A token for repositories.", env: "GITHUB_TOKEN", hosts: ["api.github.com"], get_at: "https://github.com/settings/tokens" });
const view = (entries: VaultEntry[] = []): VaultView => ({ where: "keychain", may_manage: true, entries, recipes: { providers: [deepseek], services: [github] } });
const space = { me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: () => ({ state: "asking" }), watch: () => () => undefined }, act: async () => ({}) } as unknown as Space;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const drawn = (v: VaultView, only?: "model" | "service" | "secret" | "value", initial?: string) =>
  renderToStaticMarkup(<SpaceContext value={space}><TellingContext value={telling}><ServiceForm view={v} only={only} initial={initial} onDone={() => undefined} onClose={() => undefined} /></TellingContext></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

/// Scenario: vault: A known service is added
test("a known service fills in its field, where the key is kept and the environment name", () => {
  const html = drawn(view(), undefined, "github");
  const plain = words(html);
  for (const part of ["Models", "DeepSeek", "Model provider", "Services", "GitHub", "Service", "Token", "Saved in Keychain", "Added as GITHUB_TOKEN", "Make one at github.com/settings/tokens", "Save token", "Cancel", "+ Another service"]) expect(plain).toContain(part);
  expect(html).toContain('type="password"');
  expect(plain).toContain("An agent whose access grants it gets it as GITHUB_TOKEN in the environment, or only to its tools.");
});

test("choosing a known service that is already saved replaces the token instead of adding another", () => {
  const saved: VaultEntry[] = [{ key: "github", name: "GitHub", kind: "service", recipe: "github", env: "GITHUB_TOKEN", hosts: ["api.github.com"], status: "saved", agents: ["builder"] }];
  const plain = words(drawn(view(saved), undefined, "github"));
  expect(plain).toContain("Replace token");
  expect(plain).not.toContain("Save token");
});

test("a provider is added with its key and is never shown to an agent", () => {
  const html = drawn(view(), "model", "deepseek");
  const plain = words(html);
  for (const part of ["DeepSeek", "Key", "Save key", "The router adds this key to model calls; no agent ever sees it."]) expect(plain).toContain(part);
  expect(plain).not.toContain("GitHub");
  expect(plain).not.toContain("Services");
  expect(plain).not.toContain("+ Another service");
});

/// Scenario: vault: A general secret and a value are added
test("a general secret has a name, a secret and optional hosts, and no picker", () => {
  const html = drawn(view(), "secret");
  const plain = words(html);
  for (const part of ["A secret", "Name", "Secret", "Hosts (optional)", "Save secret", "Cancel"]) expect(plain).toContain(part);
  expect(plain).not.toContain("DeepSeek");
  expect(plain).not.toContain("GitHub");
  expect(plain).toContain("never shown again");
  expect(html).toContain('type="password"');
  // Nothing typed is in the page before a person types it.
  expect(html).not.toContain("SHOP_DB\" value=");
});

test("a general value is a plain text field", () => {
  const html = drawn(view(), "value");
  const plain = words(html);
  for (const part of ["A value", "Name", "Value", "Hosts (optional)", "Save value", "readable in Settings"]) expect(plain).toContain(part);
  expect(plain).not.toContain("A secret");
});

