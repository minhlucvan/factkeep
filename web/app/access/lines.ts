import type { AgentAccessView, GrantView, ModelsView, ProviderView, Recipe, RouteModel, RouteView, UsageView, VaultEntry, VaultView } from "../../client/shapes.ts";
import { many } from "../words.ts";

/** Where the vault lives, in words. The same words stand at the top of the vault and where a key is saved. */
export function vaultScope(where: VaultView["where"]): string {
  if (where === "keychain") return "On this Mac · Keychain";
  if (where === "account") return "Factkeep Cloud · encrypted with your account";
  return "On this server";
}

export const vaultIntro = (where: VaultView["where"]): string =>
  where === "keychain"
    ? "The keys and values your agents may use. Kept in this Mac’s Keychain; never shown in pages, logs, or again after you save them."
    : where === "account"
      ? "The keys and values your agents may use. Kept encrypted in your account; available on every Mac and phone signed in to it."
      : "The keys and values your agents may use. Kept sealed on this server; never shown in pages, logs, or again after you save them.";

export const vaultNote = (where: VaultView["where"], mayManage: boolean): string =>
  `Only managers can change the vault. ${where === "account" || where === "server" ? "Values are encrypted at rest and never shown again" : "A value is never shown again"}; replacing a key here changes every agent that uses it at its next start.${mayManage ? "" : " You can look, and change nothing."}`;

/** Where a new key is kept, after Save. */
export const savedWords = (where: VaultView["where"]): string =>
  where === "keychain" ? "Saved in Keychain" : where === "account" ? "Saved in your account" : "Saved on this server";

export const keptWords = (where: VaultView["where"]): string =>
  where === "keychain" ? "This Mac’s Keychain" : where === "account" ? "Your account" : "This server";

export const kindWords = (kind: VaultEntry["kind"] | GrantView["kind"]): string =>
  kind === "model" ? "Model provider" : kind === "service" ? "Service" : kind === "secret" ? "Secret" : "Value";

export const statusWords = (entry: Pick<VaultEntry, "kind" | "status">): string => {
  if (entry.kind === "model") return entry.status === "saved" ? "Key saved" : "Key not set";
  if (entry.kind === "value") return entry.status === "saved" ? "Value saved" : "Value not set";
  return entry.status === "saved" ? "Saved" : "Not set";
};

/** What stands under the name of a vault entry: its kind, its environment name and hosts when it has them, and who uses it. */
export function entrySub(entry: Pick<VaultEntry, "kind" | "agents" | "value" | "env" | "hosts">): string {
  const users = many(entry.agents.length, "agent");
  if (entry.kind === "model") return entry.agents.length ? `${kindWords(entry.kind)} · ${users}` : kindWords(entry.kind);
  if (entry.kind === "service") {
    const parts = [kindWords(entry.kind), ...(entry.env ? [entry.env] : []), ...(entry.hosts && entry.hosts.length ? [entry.hosts.join(", ")] : []), ...(entry.agents.length ? [users] : [])];
    return parts.join(" · ");
  }
  const used = entry.agents.length ? `used by ${users}` : "no agent uses it";
  return entry.kind === "value" && entry.value ? `${entry.value} · ${used}` : used;
}

/** Who uses one entry, for the detail: the names of the agents, or that nobody does. */
export const entryUsers = (entry: Pick<VaultEntry, "agents">): string => (entry.agents.length ? `Used by ${entry.agents.join(", ")}` : "No agent uses it");

/** One of a grant, as a small label. */
export const grantHowWords = (how: GrantView["how"]): string => (how === "environment" ? "Environment" : "Tools only");

/** What a grant gives, in one line. The agent never sees a key that only its tools get. */
export function grantWords(grant: Pick<GrantView, "kind" | "env" | "how" | "hosts">): string {
  const env = grant.env;
  const how =
    grant.kind === "service"
      ? grant.how === "environment"
        ? `The agent gets the token as ${env} in its environment.`
        : `Only plugin and tool scripts get the token as ${env}; the agent never sees it.`
      : grant.kind === "secret"
        ? grant.how === "environment"
          ? `The agent can read this value as ${env}.`
          : `Only plugin and tool scripts get it as ${env}; the agent never sees it.`
        : grant.how === "environment"
          ? `Its value is in the agent’s environment as ${env}.`
          : `Only plugin and tool scripts get its value as ${env}; the agent never sees it.`;
  return grant.hosts.length ? `${how} Reaches ${grant.hosts.join(", ")}.` : how;
}

/** The hosts that a grant brings: a known service brings its own hosts. */
export const grantedHosts = (grants: readonly Pick<GrantView, "hosts">[]): string[] => [...new Set(grants.flatMap(({ hosts }) => hosts))];

/** The hosts that a person chose for the agent, without those that its grants bring. The server sends the effective hosts. */
export function ownHosts(one: Pick<AgentAccessView, "hosts" | "grants">): string[] {
  const fromGrants = new Set(grantedHosts(one.grants));
  return one.hosts.filter((host) => !fromGrants.has(host));
}

/** What a change to an agent's access sends: the action replaces these fields whole. */
export type AccessChange = { agent: string; model: string; grants: { entry: string; how: GrantView["how"] }[]; hosts: string[] };

export function accessChange(access: AgentAccessView, next: Partial<Omit<AccessChange, "agent">> = {}): AccessChange {
  return {
    agent: access.agent,
    model: next.model ?? access.model,
    grants: next.grants ?? access.grants.map(({ entry, how }) => ({ entry, how })),
    hosts: next.hosts ?? ownHosts(access),
  };
}

/** What a change to the default model sends. Absent or null is the built-in DeepSeek model. */
export const defaultModelBody = (route: string | null): { route: string | null } => ({ route });

/** The program that a model's door can serve: an Anthropic route goes to Claude Code, an OpenAI route to Codex. */
export type LaunchProgram = "claude" | "codex";
export const programForDoor = (door: RouteView["door"]): LaunchProgram => (door === "anthropic" ? "claude" : "codex");
export const programName = (program: LaunchProgram): string => (program === "claude" ? "Claude Code" : "Codex");

/** What a route says about where words may go. */
export function routeWords(route: Pick<RouteView, "models">): string {
  const names = [...new Set(route.models.map(({ provider_name }) => provider_name))];
  if (names.length === 0) return "No model is chosen yet.";
  if (names.length === 1) return `Words may go to ${names[0]}.`;
  return `Words may go to ${names[0]}${names.slice(1).map((name) => `, then ${name}`).join("")} if the first fails or runs out.`;
}

/** The models of a route, in order, with their provider: `DeepSeek · deepseek-flash`. */
export const modelWords = (model: Pick<RouteModel, "provider_name" | "model">): string => `${model.provider_name} · ${model.model}`;

/** The models of a route, in one line: the first, then how many more are tried if it fails. */
export const modelLine = (route: Pick<RouteView, "models">): string => {
  if (route.models.length === 0) return "No model";
  const first = modelWords(route.models[0]!);
  return route.models.length > 1 ? `${first} +${route.models.length - 1}` : first;
};

/** A default model in words: its model, or the name of the route that is the default. */
export const defaultModelWords = (defaultModel: RouteView | undefined): string => {
  if (!defaultModel) return "No default model";
  return defaultModel.key === "default" ? modelLine(defaultModel) : defaultModel.name;
};

/** The model an agent uses, in words. */
export function agentModelWords(access: Pick<AgentAccessView, "model" | "route" | "default_model">): string {
  if (access.model === "none") return "No model";
  if (access.model === "default") return `Default model — ${defaultModelWords(access.default_model)}`;
  return access.route?.name ?? access.model;
}

/** The choices for an agent's model: the default, its routes, and no model when it has none. */
export function modelChoices(access: Pick<AgentAccessView, "model" | "routes" | "default_model">): { id: string; name: string; says?: string }[] {
  return [
    { id: "default", name: `Default model — ${defaultModelWords(access.default_model)}`, says: "Every agent uses it unless it picks another" },
    ...access.routes.map((route) => ({ id: route.key, name: route.name, says: routeWords(route) })),
    ...(access.model === "none" ? [{ id: "none", name: "No model", says: "No model call is made" }] : []),
  ];
}

/** The suggested models of a provider, in words. */
export const providerModels = (provider: Pick<ProviderView, "models">): string => (provider.models.length ? `${many(provider.models.length, "model")} · ${provider.models.join(", ")}` : "No suggested models");

/** The providers that can be tried on one door. Without recipes, all of them are offered and the server says why one does not fit. */
export function providersForDoor(providers: readonly ProviderView[], recipes: readonly Recipe[], door: RouteView["door"]): ProviderView[] {
  if (recipes.length === 0) return [...providers];
  const protocol = new Map(recipes.map(({ key, protocol }) => [key, protocol]));
  return providers.filter(({ recipe }) => protocol.get(recipe) === undefined || protocol.get(recipe) === door);
}

/** The recipe of a provider or service. */
export const recipeOf = (recipes: readonly Recipe[], key: string | undefined): Recipe | undefined => recipes.find((one) => one.key === key);

/** The body of a route that is saved: new or changed. */
export const routeBody = (name: string, door: RouteView["door"], models: readonly RouteModel[], allow?: boolean): { name: string; door: RouteView["door"]; models: { provider: string; model: string }[]; allow?: boolean } => ({
  name: name.trim(),
  door,
  models: models.map(({ provider, model }) => ({ provider, model })),
  ...(allow && { allow: true }),
});

/** Whether a refusal asks a person to say yes to a new destination. */
export const asksForYes = (error: unknown): boolean => typeof error === "object" && error !== null && "code" in error && (error as { code?: unknown }).code === "needs_yes";

/** A new provider or service is added with its recipe and the value that a person typed. The value is never shown again. */
export const recipeAddBody = (recipe: Pick<Recipe, "kind" | "key">, value: string): { kind: Recipe["kind"]; recipe: string; value: string } => ({ kind: recipe.kind, recipe: recipe.key, value });

/** A custom address: its name, its protocol, its address and its key. */
export const customAddBody = (name: string, protocol: "anthropic" | "openai", baseUrl: string, value: string): { kind: "model"; recipe: "custom"; name: string; protocol: "anthropic" | "openai"; base_url: string; value: string } => ({ kind: "model", recipe: "custom", name: name.trim(), protocol, base_url: baseUrl.trim(), value });

/** A general secret or value is added with its name and value. */
export function generalAddBody(kind: "secret" | "value", name: string, value: string, hosts: readonly string[]): { kind: "secret" | "value"; name: string; value: string; hosts?: string[] } {
  return { kind, name: name.trim(), value, ...(hosts.length > 0 && { hosts: [...hosts] }) };
}

/** A host that a person typed, as a list: commas or spaces split them. */
export const hostsOf = (words: string): string[] => [...new Set(words.split(/[\s,]+/).map((one) => one.trim().toLowerCase()).filter((one) => one !== ""))];

/** What today’s use is, in tokens and calls. */
export const usageWords = (usage: Pick<UsageView, "tokens" | "calls">): string => `${usage.tokens.toLocaleString("en-GB")} ${usage.tokens === 1 ? "token" : "tokens"} · ${usage.calls.toLocaleString("en-GB")} ${usage.calls === 1 ? "call" : "calls"}`;

/** The router, in words. */
export const routerWords = (router: ModelsView["router"]): string => (router === "local" ? "Router on this Mac" : "Router on this server");

/** The warning that a window program runs outside the wall. `programName` is Claude Code or Codex. */
export const launchWarning = (programName: string): string => `${programName} runs outside Factkeep’s wall, so it can read these environment values and reach the network. The provider keys stay in Factkeep: the router adds them to its model calls.`;

/** A route uses a model’s route in words: `Smart · 2 models` or no route. */
export const routeChoice = (routes: readonly RouteView[]): { id: string; name: string }[] => [{ id: "", name: "No model route" }, ...routes.map(({ key, name }) => ({ id: key, name }))];

/** Whether a route has a provider that is not saved. */
export const routeMissingKey = (route: RouteView, providers: readonly ProviderView[]): string[] => {
  const saved = new Map(providers.map(({ key, status }) => [key, status === "saved"]));
  return [...new Set(route.models.map(({ provider }) => provider))].filter((key) => saved.get(key) === false);
};

/** The providers of a route, for a short label. */
export const routeProviders = (route: Pick<RouteView, "models">): string[] => [...new Set(route.models.map(({ provider_name }) => provider_name))];

/** A route’s models are changed; a new model is of the provider that is chosen. */
export function addModelTo(models: readonly RouteModel[], provider: ProviderView, model: string): RouteModel[] {
  const one = { provider: provider.key, provider_name: provider.name, model: model.trim() };
  return model.trim() && !models.some((old) => old.provider === one.provider && old.model === one.model) ? [...models, one] : [...models];
}

/** The suggested models of a provider that is chosen. */
export const modelsOfProvider = (provider: ProviderView): string[] => provider.models;

/** `GET /v1/launch` takes one of these two programs. */
export const launchPrograms = ["claude", "codex"] as const;

/** Whether the vault has an entry for a recipe. */
export const entryOfRecipe = (vault: Pick<VaultView, "entries">, recipe: string): VaultEntry | undefined => vault.entries.find((entry) => entry.recipe === recipe);

/** A recipe that a person chooses in the picker: its kind is the kind of the entry that it makes. */
export const isModelRecipe = (recipe: Pick<Recipe, "kind">): boolean => recipe.kind === "model";

/** The two kinds of a general entry. */
export const generalKinds = [{ id: "secret", name: "Secret" }, { id: "value", name: "Value" }] as const;
