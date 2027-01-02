import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Recipe, VaultEntry, VaultView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { SpaceContext } from "../using.tsx";
import { EntryDetail, Vault } from "./vault.tsx";
import { VAULT } from "../questions.ts";

const recipe = (over: Partial<Recipe> & Pick<Recipe, "key" | "name" | "kind">): Recipe => ({ about: "About this one.", ...over });
const deepseek = recipe({ key: "deepseek", name: "DeepSeek", kind: "model", about: "Models from DeepSeek.", protocol: "anthropic", base_url: "https://api.deepseek.com/anthropic", models: ["deepseek-flash", "deepseek-v4-pro"], get_at: "https://platform.deepseek.com/api_keys" });
const github = recipe({ key: "github", name: "GitHub", kind: "service", about: "A token for repositories.", env: "GITHUB_TOKEN", hosts: ["api.github.com"], get_at: "https://github.com/settings/tokens" });
const entries = (): VaultEntry[] => [
  { key: "deepseek", name: "DeepSeek", kind: "model", recipe: "deepseek", status: "saved", agents: ["builder", "shop"], protocol: "anthropic", base_url: "https://api.deepseek.com/anthropic" },
  { key: "github", name: "GitHub", kind: "service", recipe: "github", env: "GITHUB_TOKEN", hosts: ["api.github.com"], status: "saved", agents: ["builder"] },
  { key: "shop-db", name: "SHOP_DB", kind: "secret", status: "saved", agents: ["builder", "shop"] },
  { key: "shop-base-url", name: "SHOP_BASE_URL", kind: "value", status: "saved", value: "shop.example", agents: ["builder", "shop"] },
];
const vault = (mayManage: boolean, list: VaultEntry[] = entries()): VaultView => ({ where: "keychain", may_manage: mayManage, entries: list, recipes: { providers: [deepseek], services: [github] } });
const space = (answers: Record<string, unknown>): Space => ({ me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: (question: string) => (answers[question] === undefined ? { state: "asking" } : { state: "fresh", answer: { value: answers[question], at: 1 } }), watch: () => () => undefined } }) as unknown as Space;
const drawn = (view: VaultView) => renderToStaticMarkup(<SpaceContext value={space({ [VAULT]: view })}><Vault /></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

/// Scenario: vault: A known service is added
test("the vault lists saved services with their environment name and the agents that use them", () => {
  const html = drawn(vault(true));
  const plain = words(html);
  for (const part of ["Vault", "On this Mac · Keychain", "DeepSeek", "Key saved", "Model provider · 2 agents", "GitHub", "Saved", "Service · GITHUB_TOKEN · api.github.com · 1 agent", "+ Add a service", "+ Add a secret", "+ Add a value"]) expect(plain).toContain(part);
  expect(plain).toContain("The keys and values your agents may use");
});

test("the vault shows a plain value to a manager, and no secret value is in the page", () => {
  const html = drawn(vault(true));
  expect(words(html)).toContain("shop.example · used by 2 agents");
  expect(words(html)).toContain("SHOP_DB");
  expect(words(html)).not.toContain("shop-db");
});

/// Scenario: vault: A read-only person sees no value
test("a read-only person sees the entries and no value, and has nothing to add or change", () => {
  const html = drawn(vault(false));
  const plain = words(html);
  for (const part of ["DeepSeek", "GitHub", "SHOP_DB", "SHOP_BASE_URL", "On this Mac · Keychain"]) expect(plain).toContain(part);
  // Even if a server sent the value, a non-manager does not see it.
  expect(plain).not.toContain("shop.example");
  expect(plain).not.toContain("+ Add a service");
  expect(plain).not.toContain("+ Add a secret");
  expect(plain).not.toContain("+ Add a value");
  expect(plain).toContain("Only managers can change the vault");
  expect(plain).toContain("You can look, and change nothing.");
});

const detail = ({ entry, view = vault(true), value = "", manager = true, isAskingRemove = false }: { entry: VaultEntry; view?: VaultView; value?: string; manager?: boolean; isAskingRemove?: boolean }) => {
  const v = manager ? view : { ...view, may_manage: false };
  return renderToStaticMarkup(
    <EntryDetail entry={entry} vault={v} value={value} onValue={() => undefined} onSave={() => undefined} onAskRemove={() => undefined} onRemove={() => undefined} onCancelRemove={() => undefined} isAskingRemove={isAskingRemove} isSending={false} why="" />,
  );
};

/// Scenario: vault: A secret is never returned
test("a secret can be replaced but its old value is never shown", () => {
  const entry = entries()[1]!;
  const html = detail({ entry });
  const plain = words(html);
  for (const part of ["Service", "Saved", "GITHUB_TOKEN", "Used by builder", "api.github.com", "This Mac’s Keychain", "New token", "Replace token", "Get a key at"]) expect(plain).toContain(part);
  expect(html).toContain('type="password"');
  expect(html).not.toContain("Replace secret");
  expect(plain).not.toContain("shop.example");
});

/// Scenario: vault: A value is shown only to a manager
test("a plain value is shown and edited by a manager, and hidden from everyone else", () => {
  const entry = entries()[3]!;
  const managerHtml = words(detail({ entry, value: "shop.example" }));
  expect(managerHtml).toContain("The value now: shop.example");
  expect(managerHtml).toContain("Value saved");
  expect(managerHtml).toContain("Save value");
  const otherHtml = words(detail({ entry, manager: false }));
  expect(otherHtml).toContain("Only managers can see this value.");
  expect(otherHtml).not.toContain("shop.example");
  expect(otherHtml).toContain("Only managers can change the vault.");
});

test("an entry that is used says who uses it and is not removed from here; one that nobody uses can be", () => {
  const used = words(detail({ entry: entries()[1]! }));
  expect(used).toContain("Used by builder");
  expect(used).toContain("Remove it from builder first.");
  expect(used).not.toContain("Remove it\"");
  const unused: VaultEntry = { key: "shop-db", name: "SHOP_DB", kind: "secret", status: "saved", agents: [] };
  expect(words(detail({ entry: unused }))).toContain("Remove");
  expect(words(detail({ entry: unused, isAskingRemove: true }))).toContain("Remove SHOP_DB?");
});

/// Scenario: vault: A used entry is not removed
test("an entry names the agents that use it", () => {
  expect(words(detail({ entry: { key: "github", name: "GitHub", kind: "service", recipe: "github", env: "GITHUB_TOKEN", status: "saved", agents: ["builder", "shop"] } }))).toContain("Used by builder, shop");
});

