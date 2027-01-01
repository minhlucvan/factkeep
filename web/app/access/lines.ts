import type { GrantView, ModelsView, ProfileView, ProviderView, Recipe, RouteModel, RouteView, UsageView, VaultEntry, VaultView } from "../../client/shapes.ts";
import { many, nameOf } from "../words.ts";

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
  `Only managers can change the vault. ${where === "account" || where === "server" ? "Values are encrypted at rest and never shown again" : "A value is never shown again"}; replacing a key here changes every profile that uses it at its next start.${mayManage ? "" : " You can look, and change nothing."}`;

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
export function entrySub(entry: Pick<VaultEntry, "kind" | "profiles" | "value" | "env" | "hosts">): string {
  const profiles = many(entry.profiles.length, "profile");
  if (entry.kind === "model") return entry.profiles.length ? `${kindWords(entry.kind)} · ${profiles}` : kindWords(entry.kind);
  if (entry.kind === "service") {
    const parts = [kindWords(entry.kind), ...(entry.env ? [entry.env] : []), ...(entry.hosts && entry.hosts.length ? [entry.hosts.join(", ")] : []), ...(entry.profiles.length ? [profiles] : [])];
    return parts.join(" · ");
  }
  const used = entry.profiles.length ? `used by ${profiles}` : "no profile uses it";
  return entry.kind === "value" && entry.value ? `${entry.value} · ${used}` : used;
}

/** Who uses one entry, for the detail: the names of the profiles, or that nobody does. */
export const entryUsers = (entry: Pick<VaultEntry, "profiles">): string => (entry.profiles.length ? `Used by ${entry.profiles.join(", ")}` : "No profile uses it");

/** The profiles that use a profile: the assigned agents, in words. */
export const profileUsedBy = (agents: readonly string[]): string => (agents.length === 0 ? "used by no agent" : `used by ${agents.map(nameOf).join(", ")}`);
export const profileUsedCount = (agents: readonly string[]): string => `used by ${many(agents.length, "agent")}`;

/** A value or a key line of an entry. */
export const entryEnv = (entry: Pick<VaultEntry, "env">): string | undefined => entry.env;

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

/** The hosts that a person chose for the profile, without those that its grants bring. The server sends the effective hosts. */
export function ownHosts(profile: Pick<ProfileView, "hosts" | "grants">): string[] {
  const fromGrants = new Set(grantedHosts(profile.grants));
  return profile.hosts.filter((host) => !fromGrants.has(host));
}

export type GrantChange = { entry: string; how: GrantView["how"] };
export type ProfileChange = { key: string; name: string; about: string; route: string | null; grants: GrantChange[]; hosts: string[] };

/** What a change to a profile sends: the action replaces these fields whole. */
export function profileChange(profile: ProfileView, next: Partial<Omit<ProfileChange, "key">> = {}): ProfileChange {
  return {
    key: profile.key,
    name: next.name ?? profile.name,
    about: next.about ?? profile.about,
    route: next.route !== undefined ? next.route : (profile.route?.key ?? null),
    grants: next.grants ?? profile.grants.map(({ entry, how }) => ({ entry, how })),
    hosts: next.hosts ?? ownHosts(profile),
  };
}

/** A new profile is made with these. Without a route it is a name and no model. */
export const profileAddBody = (name: string, about: string, route: string | null): { name: string; about?: string; route?: string } => ({
  name: name.trim(),
  ...(about.trim() && { about: about.trim() }),
  ...(route && { route }),
});

/** The profile that a person chooses for a new agent, or Default. */
export const chosenProfile = (profiles: readonly ProfileView[], chosen: string | undefined): ProfileView | undefined =>
  profiles.find(({ key }) => key === chosen) ?? profiles.find(({ is_default }) => is_default);

/** The program that a profile’s door can serve: an Anthropic route goes to Claude Code, an OpenAI route to Codex. */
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

/** A profile can be opened with a program when its route uses the door that the program speaks and every key of the route is saved. */
export function canLaunch(profile: Pick<ProfileView, "route" | "key_ready" | "is_default">, program: LaunchProgram): boolean {
  return profile.key_ready && profile.route !== undefined && programForDoor(profile.route.door) === program;
}


/** A route uses a profile’s route in words: `Smart · 2 models` or no route. */
export const routeChoice = (routes: readonly RouteView[]): { id: string; name: string }[] => [{ id: "", name: "No model route" }, ...routes.map(({ key, name }) => ({ id: key, name }))];

/** Whether a route has a provider that is not saved. */
export const routeMissingKey = (route: RouteView, providers: readonly ProviderView[]): string[] => {
  const saved = new Map(providers.map(({ key, status }) => [key, status === "saved"]));
  return [...new Set(route.models.map(({ provider }) => provider))].filter((key) => saved.get(key) === false);
};

/** The providers of a route, for a short label. */
export const routeProviders = (route: Pick<RouteView, "models">): string[] => [...new Set(route.models.map(({ provider_name }) => provider_name))];

/** A profile’s route, or that it has none. */
export const profileRouteWords = (profile: Pick<ProfileView, "route">): string => (profile.route ? profile.route.name : "No model route");

/** A route’s models are changed; a new model is of the provider that is chosen. */
export function addModelTo(models: readonly RouteModel[], provider: ProviderView, model: string): RouteModel[] {
  const one = { provider: provider.key, provider_name: provider.name, model: model.trim() };
  return model.trim() && !models.some((old) => old.provider === one.provider && old.model === one.model) ? [...models, one] : [...models];
}

/** The suggested models of a provider that is chosen. */
export const modelsOfProvider = (provider: ProviderView): string[] => provider.models;

/** `GET /v1/launch` takes one of these two programs. */
export const launchPrograms = ["claude", "codex"] as const;

/** The table of profiles, by key, for matching an assignment to a name. */
export const byProfile = (profiles: readonly ProfileView[]): Map<string, ProfileView> => new Map(profiles.map((profile) => [profile.key, profile]));

/** The profile of an agent: its own, or Default. */
export function profileOfAgent(profiles: readonly ProfileView[], key: string | undefined): ProfileView | undefined {
  return profiles.find((profile) => profile.key === key) ?? profiles.find((profile) => profile.is_default);
}

/** Whether the vault has an entry for a recipe. */
export const entryOfRecipe = (vault: Pick<VaultView, "entries">, recipe: string): VaultEntry | undefined => vault.entries.find((entry) => entry.recipe === recipe);

/** A recipe that a person chooses in the picker: its kind is the kind of the entry that it makes. */
export const isModelRecipe = (recipe: Pick<Recipe, "kind">): boolean => recipe.kind === "model";

/** The two kinds of a general entry. */
export const generalKinds = [{ id: "secret", name: "Secret" }, { id: "value", name: "Value" }] as const;

