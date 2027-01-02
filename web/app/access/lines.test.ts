import { expect, test } from "vitest";

import type { AgentAccessView, ProviderView, Recipe, RouteView, VaultEntry } from "../../client/shapes.ts";
import { accessChange, addModelTo, agentModelWords, asksForYes, defaultModelBody, defaultModelWords, entrySub, entryUsers, generalAddBody, grantWords, grantedHosts, hostsOf, launchWarning, modelChoices, modelLine, modelWords, ownHosts, providerModels, providersForDoor, recipeAddBody, routeBody, routeChoice, routeWords, routerWords, savedWords, statusWords, usageWords, vaultIntro, vaultNote, vaultScope } from "./lines.ts";

const route = (models: RouteView["models"], over: Partial<RouteView> = {}): RouteView => ({ key: "smart", name: "Smart", door: "anthropic", models, agents: ["builder"], default: false, ...over });
const access = (over: Partial<AgentAccessView> = {}): AgentAccessView => ({ agent: "agents/builder", name: "builder", may_manage: true, model: "smart", route: route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }]), key_ready: true, default_model: route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }], { key: "default", name: "Default model", default: true, agents: [] }), routes: [route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }])], grants: [{ entry: "github", name: "GitHub", kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] }], hosts: ["api.github.com", "shop.example"], ...over });
const provider = (over: Partial<ProviderView> = {}): ProviderView => ({ key: "deepseek", name: "DeepSeek", recipe: "deepseek", status: "saved", models: ["deepseek-flash", "deepseek-v4-pro"], ...over });
const recipe = (key: string, cert: "model" | "service", more: Partial<Recipe> = {}): Recipe => ({ key, name: key === "deepseek" ? "DeepSeek" : "GitHub", about: "About.", kind: cert, ...more });

/// Scenario: vault: A known service is added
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
  const a = (kind: VaultEntry["kind"], agents: string[], value?: string): VaultEntry => ({ key: "k", name: "N", kind, status: "saved", agents, ...(value !== undefined && { value }) });
  expect(entrySub(a("model", ["builder", "shop"]))).toBe("Model provider · 2 agents");
  expect(entrySub(a("service", ["builder"]))).toBe("Service · 1 agent");
  expect(entrySub(a("secret", []))).toBe("no agent uses it");
  expect(entrySub(a("value", ["builder", "shop"], "shop.example"))).toBe("shop.example · used by 2 agents");
  expect(entryUsers(a("secret", ["builder", "shop"]))).toBe("Used by builder, shop");
});

/// Scenario: agent-profiles: An agent is granted a service in the environment
test("a grant says the environment name and how the agent gets it", () => {
  expect(grantWords({ kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] })).toBe("The agent gets the token as GITHUB_TOKEN in its environment. Reaches api.github.com.");
  expect(grantWords({ kind: "service", env: "GITHUB_TOKEN", how: "tools", hosts: [] })).toBe("Only plugin and tool scripts get the token as GITHUB_TOKEN; the agent never sees it.");
  expect(grantWords({ kind: "secret", env: "SHOP_DB", how: "environment", hosts: ["shop.example"] })).toBe("The agent can read this value as SHOP_DB. Reaches shop.example.");
  expect(grantWords({ kind: "secret", env: "SHOP_DB", how: "tools", hosts: [] })).toBe("Only plugin and tool scripts get it as SHOP_DB; the agent never sees it.");
  expect(grantWords({ kind: "value", env: "SHOP_BASE_URL", how: "environment", hosts: [] })).toBe("Its value is in the agent’s environment as SHOP_BASE_URL.");
});

/// Scenario: agent-profiles: An agent is given a model and grants
test("an access change carries the whole state, and its own hosts are those that grants do not bring", () => {
  const one = access();
  expect(grantedHosts(one.grants)).toEqual(["api.github.com"]);
  expect(ownHosts(one)).toEqual(["shop.example"]);
  expect(accessChange(one, { model: "default" })).toEqual({ agent: "agents/builder", model: "default", grants: [{ entry: "github", how: "environment" }], hosts: ["shop.example"] });
  expect(accessChange(one, { grants: [] })).toMatchObject({ model: "smart", grants: [], hosts: ["shop.example"] });
  expect(accessChange(one, { hosts: [] })).toMatchObject({ model: "smart", hosts: [] });
  expect(defaultModelBody("fast")).toEqual({ route: "fast" });
  expect(defaultModelBody(null)).toEqual({ route: null });
});

test("an agent’s model is in words, with the default model or another and no profile", () => {
  expect(agentModelWords(access())).toBe("Smart");
  expect(agentModelWords(access({ model: "default", route: route([]) }))).toBe("Default model — DeepSeek · deepseek-flash");
  expect(agentModelWords(access({ model: "none", route: undefined }))).toBe("No model");
  expect(agentModelWords(access({ model: "none", route: undefined })).toLowerCase()).not.toContain("profile");
  expect(modelChoices(access({ model: "default" })).map(({ id }) => id)).toEqual(["default", "smart"]);
  expect(modelChoices(access({ model: "none" })).map(({ id }) => id)).toEqual(["default", "smart", "none"]);
  expect(defaultModelWords(access().default_model)).toBe("DeepSeek · deepseek-flash");
  expect(defaultModelWords(route([{ provider: "ds", provider_name: "DeepSeek", model: "deepseek-v4-pro" }], { key: "fast", name: "Fast" }))).toBe("Fast");
  expect(defaultModelWords(undefined)).toBe("No default model");
  expect(modelLine(route([]))).toBe("No model");
  expect(modelLine(route([{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }, { provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-v4-pro" }]))).toBe("DeepSeek · deepseek-flash +1");
});

/// Scenario: model-router: A route is added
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

/// Scenario: vault: A general secret and a value are added
test("a general entry and a recipe entry are sent with what the server asks for", () => {
  expect(recipeAddBody({ kind: "service", key: "github" }, "abc")).toEqual({ kind: "service", recipe: "github", value: "abc" });
  expect(recipeAddBody({ kind: "model", key: "deepseek" }, "abc")).toEqual({ kind: "model", recipe: "deepseek", value: "abc" });
  expect(generalAddBody("secret", " SHOP_DB ", "abc", ["shop.example"])).toEqual({ kind: "secret", name: "SHOP_DB", value: "abc", hosts: ["shop.example"] });
  expect(generalAddBody("value", "SHOP_BASE_URL", "shop.example", [])).toEqual({ kind: "value", name: "SHOP_BASE_URL", value: "shop.example" });
  expect(hostsOf("API.Example.com, b.example.com  c.example.com")).toEqual(["api.example.com", "b.example.com", "c.example.com"]);
});

/// Scenario: model-router: Usage is counted per route and agent
test("use and the router are in words, and a launch says what the wall does not cover", () => {
  expect(usageWords({ tokens: 148200, calls: 24 })).toBe("148,200 tokens · 24 calls");
  expect(usageWords({ tokens: 1, calls: 1 })).toBe("1 token · 1 call");
  expect(routerWords("local")).toBe("Router on this Mac");
  expect(routerWords("server")).toBe("Router on this server");
  expect(launchWarning("Claude Code")).toContain("runs outside Factkeep’s wall");
  expect(launchWarning("Codex")).toContain("provider keys stay in Factkeep");
  expect(launchWarning("Codex")).toContain("router adds them to its model calls");
});
