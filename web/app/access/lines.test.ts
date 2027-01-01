import { expect, test } from "vitest";

import type { ProfileView, ProviderView, Recipe, RouteView, VaultEntry } from "../../client/shapes.ts";
import { addModelTo, asksForYes, canLaunch, entrySub, entryUsers, generalAddBody, grantWords, grantedHosts, hostsOf, launchWarning, modelWords, ownHosts, profileAddBody, profileChange, profileUsedBy, profileUsedCount, providerModels, providersForDoor, recipeAddBody, routeBody, routeChoice, routeWords, routerWords, savedWords, statusWords, usageWords, vaultIntro, vaultNote, vaultScope } from "./lines.ts";

const route = (models: RouteView["models"], over: Partial<RouteView> = {}): RouteView => ({ key: "smart", name: "Smart", door: "anthropic", models, profiles: ["Coder"], ...over });
const profile = (over: Partial<ProfileView> = {}): ProfileView => ({ key: "coder", name: "Coder", about: "Code and GitHub.", route: route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }]), grants: [{ entry: "github", name: "GitHub", kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] }], hosts: ["api.github.com", "shop.example"], agents: ["agents/builder"], is_default: false, key_ready: true, ...over });
const provider = (over: Partial<ProviderView> = {}): ProviderView => ({ key: "deepseek", name: "DeepSeek", recipe: "deepseek", status: "saved", models: ["deepseek-flash", "deepseek-v4-pro"], ...over });
const recipe = (key: string, cert: "model" | "service", more: Partial<Recipe> = {}): Recipe => ({ key, name: key === "deepseek" ? "DeepSeek" : "GitHub", about: "About.", kind: cert, ...more });

// Scenario: vault: A known service is added
test("the vault says where it lives, what each entry is and who uses it", () => {
  expect(["keychain", "server", "account"].map((where) => vaultScope(where as never))).toEqual(["On this Mac · Keychain", "On this server", "Factkeep Cloud · encrypted with your account"]);
  expect(savedWords("keychain")).toBe("Saved in Keychain");
  expect(vaultIntro("keychain")).toContain("Kept in this Mac’s Keychain");
  expect(vaultNote("keychain", true)).toContain("Only managers can change the vault");
  expect(vaultNote("keychain", false)).toContain("change nothing");
  expect(statusWords({ kind: "model", status: "saved" })).toBe("Key saved");
  expect(statusWords({ kind: "model", status: "not_set" })).toBe("Key not set");
  expect(statusWords({ kind: "service", status: "saved" })).toBe("Saved");
  expect(statusWords({ kind: "service", status: "not_set" })).toBe("Not set");
  expect(statusWords({ kind: "value", status: "saved" })).toBe("Value saved");
  const a = (kind: VaultEntry["kind"], profiles: string[], value?: string): VaultEntry => ({ key: "k", name: "N", kind, status: "saved", profiles, ...(value !== undefined && { value }) });
  expect(entrySub(a("model", ["Coder", "Shop"]))).toBe("Model provider · 2 profiles");
  expect(entrySub(a("service", ["Coder"]))).toBe("Service · 1 profile");
  expect(entrySub(a("secret", []))).toBe("no profile uses it");
  expect(entrySub(a("value", ["Coder", "Shop"], "shop.example"))).toBe("shop.example · used by 2 profiles");
  expect(entryUsers(a("secret", ["Coder", "Shop"]))).toBe("Used by Coder, Shop");
});

// Scenario: agent-profiles: A profile grants a service in the environment
test("a grant says the environment name and how the agent gets it", () => {
  expect(grantWords({ kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] })).toBe("The agent gets the token as GITHUB_TOKEN in its environment. Reaches api.github.com.");
  expect(grantWords({ kind: "service", env: "GITHUB_TOKEN", how: "tools", hosts: [] })).toBe("Only plugin and tool scripts get the token as GITHUB_TOKEN; the agent never sees it.");
  expect(grantWords({ kind: "secret", env: "SHOP_DB", how: "environment", hosts: ["shop.example"] })).toBe("The agent can read this value as SHOP_DB. Reaches shop.example.");
  expect(grantWords({ kind: "secret", env: "SHOP_DB", how: "tools", hosts: [] })).toBe("Only plugin and tool scripts get it as SHOP_DB; the agent never sees it.");
  expect(grantWords({ kind: "value", env: "SHOP_BASE_URL", how: "environment", hosts: [] })).toBe("Its value is in the agent’s environment as SHOP_BASE_URL.");
});

test("a profile change carries the whole state, and its own hosts are those that grants do not bring", () => {
  const p = profile();
  expect(grantedHosts(p.grants)).toEqual(["api.github.com"]);
  expect(ownHosts(p)).toEqual(["shop.example"]);
  expect(profileChange(p, { name: "Builder" })).toEqual({ key: "coder", name: "Builder", about: "Code and GitHub.", route: "smart", grants: [{ entry: "github", how: "environment" }], hosts: ["shop.example"] });
  expect(profileChange(p, { route: null })).toMatchObject({ route: null, grants: [{ entry: "github", how: "environment" }], hosts: ["shop.example"] });
  expect(profileAddBody("  Shop ", " Orders. ", "fast")).toEqual({ name: "Shop", about: "Orders.", route: "fast" });
  expect(profileAddBody("Shop", "", null)).toEqual({ name: "Shop" });
});

test("who uses a profile, and which profile an agent has", () => {
  expect(profileUsedBy([])).toBe("used by no agent");
  expect(profileUsedBy(["agents/builder", "agents/writer"])).toBe("used by builder, writer");
  expect(profileUsedCount(["agents/builder"])).toBe("used by 1 agent");
  expect(profileUsedCount([])).toBe("used by 0 agents");
});

// Scenario: model-router: A route is added
test("a route says where words may go and how its models are shown", () => {
  expect(routeWords(route([]))).toBe("No model is chosen yet.");
  expect(routeWords(route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }]))).toBe("Words may go to DeepSeek.");
  expect(routeWords(route([{ provider: "anthropic", provider_name: "Anthropic", model: "claude-sonnet" }, { provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-v4-pro" }]))).toBe("Words may go to Anthropic, then DeepSeek if the first fails or runs out.");
  expect(modelWords({ provider_name: "DeepSeek", model: "deepseek-flash" })).toBe("DeepSeek · deepseek-flash");
  expect(providerModels({ models: ["a", "b"] } as ProviderView)).toBe("2 models · a, b");
  expect(providerModels({ models: [] } as unknown as ProviderView)).toBe("No suggested models");
  expect(routeChoice([route([], { key: "fast", name: "Fast" })])).toEqual([{ id: "", name: "No model route" }, { id: "fast", name: "Fast" }]);
});

test("a route sends only its models and door, and a new destination can need a yes", () => {
  expect(routeBody(" Fast ", "anthropic", [{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }])).toEqual({ name: "Fast", door: "anthropic", models: [{ provider: "deepseek", model: "deepseek-flash" }] });
  expect(routeBody("Smart", "anthropic", [], true)).toEqual({ name: "Smart", door: "anthropic", models: [], allow: true });
  expect(asksForYes({ code: "needs_yes" })).toBe(true);
  expect(asksForYes({ code: "invalid" })).toBe(false);
  expect(asksForYes(new Error("needs_yes"))).toBe(false);
});

test("providers for a door, and adding a model once", () => {
  const providers = [provider(), provider({ key: "openai", name: "OpenAI", recipe: "openai" })];
  const recipes = [recipe("deepseek", "model", { protocol: "anthropic" }), recipe("openai", "model", { protocol: "openai" })];
  expect(providersForDoor(providers, recipes, "anthropic").map(({ key }) => key)).toEqual(["deepseek"]);
  expect(providersForDoor(providers, recipes, "openai").map(({ key }) => key)).toEqual(["openai"]);
  expect(providersForDoor(providers, [], "openai").map(({ key }) => key)).toEqual(["deepseek", "openai"]);
  const one = addModelTo([], providers[0]!, "deepseek-flash");
  expect(one).toEqual([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }]);
  expect(addModelTo(one, providers[0]!, "deepseek-flash")).toEqual(one);
  expect(addModelTo(one, providers[0]!, "deepseek-v4-pro")).toHaveLength(2);
});

// Scenario: vault: A general secret and a value are added
test("a general entry and a recipe entry are sent with what the server asks for", () => {
  expect(recipeAddBody({ kind: "service", key: "github" }, "abc")).toEqual({ kind: "service", recipe: "github", value: "abc" });
  expect(recipeAddBody({ kind: "model", key: "deepseek" }, "abc")).toEqual({ kind: "model", recipe: "deepseek", value: "abc" });
  expect(generalAddBody("secret", " SHOP_DB ", "abc", ["shop.example"])).toEqual({ kind: "secret", name: "SHOP_DB", value: "abc", hosts: ["shop.example"] });
  expect(generalAddBody("value", "SHOP_BASE_URL", "shop.example", [])).toEqual({ kind: "value", name: "SHOP_BASE_URL", value: "shop.example" });
  expect(hostsOf("API.Example.com, b.example.com  c.example.com")).toEqual(["api.example.com", "b.example.com", "c.example.com"]);
});

// Scenario: model-router: Usage is counted per route and profile
test("use and the router are in words, and a launch says what the wall does not cover", () => {
  expect(usageWords({ tokens: 148200, calls: 24 })).toBe("148,200 tokens · 24 calls");
  expect(usageWords({ tokens: 1, calls: 1 })).toBe("1 token · 1 call");
  expect(routerWords("local")).toBe("Router on this Mac");
  expect(routerWords("server")).toBe("Router on this server");
  expect(launchWarning("Claude Code")).toContain("runs outside Factkeep’s wall");
  expect(launchWarning("Codex")).toContain("provider keys stay in Factkeep");
  expect(launchWarning("Codex")).toContain("router adds them to its model calls");
});

test("a profile can be opened only on its route’s door, and only when its keys are saved", () => {
  expect(canLaunch(profile(), "claude")).toBe(true);
  expect(canLaunch(profile(), "codex")).toBe(false);
  expect(canLaunch(profile({ route: route([], { door: "openai" }) }), "codex")).toBe(true);
  expect(canLaunch(profile({ key_ready: false }), "claude")).toBe(false);
  expect(canLaunch(profile({ route: undefined }), "claude")).toBe(false);
});

