import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Agents, GrantView, ProfileView, ProfilesView, Recipe, RouteView, VaultView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { AGENTS, PROFILES, VAULT } from "../questions.ts";
import { SpaceContext, TellingContext, type Telling } from "../using.tsx";
import { ProfileDetail, Profiles, ProfileMenu } from "./profiles.tsx";

const recipe = (over: Partial<Recipe> & Pick<Recipe, "key" | "name" | "kind">): Recipe => ({ about: "About this one.", ...over });
const deepseek = recipe({ key: "deepseek", name: "DeepSeek", kind: "model", protocol: "anthropic", models: ["deepseek-flash"] });
const github = recipe({ key: "github", name: "GitHub", kind: "service", env: "GITHUB_TOKEN", hosts: ["api.github.com"] });
const githubGrant: GrantView = { entry: "github", name: "GitHub", kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] };
const secretGrant: GrantView = { entry: "shop-db", name: "SHOP_DB", kind: "secret", env: "SHOP_DB", how: "tools", hosts: [] };
const smart = (over: Partial<RouteView> = {}): RouteView => ({ key: "smart", name: "Smart", door: "anthropic", models: [{ provider: "anthropic", provider_name: "Anthropic", model: "claude-sonnet" }, { provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-v4-pro" }], profiles: ["Coder"], ...over });
const fast = (): RouteView => ({ key: "fast", name: "Fast", door: "anthropic", models: [{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }], profiles: ["Default"] });
const coder = (over: Partial<ProfileView> = {}): ProfileView => ({ key: "coder", name: "Coder", about: "Code, files and GitHub.", route: smart(), grants: [githubGrant, secretGrant], hosts: ["api.github.com", "shop.example"], agents: ["agents/builder"], is_default: false, key_ready: true, ...over });
const fallback = (): ProfileView => ({ key: "default", name: "Default", about: "A model only. For agents that need nothing else.", route: fast(), grants: [], hosts: [], agents: [], is_default: true, key_ready: true });
const profiles = (mayManage = true): ProfilesView => ({ may_manage: mayManage, profiles: [fallback(), coder()] });
const vault = (mayManage = true): VaultView => ({
  where: "keychain",
  may_manage: mayManage,
  entries: [
    { key: "github", name: "GitHub", kind: "service", recipe: "github", env: "GITHUB_TOKEN", hosts: ["api.github.com"], status: "saved", profiles: ["Coder"] },
    { key: "shop-db", name: "SHOP_DB", kind: "secret", status: "saved", profiles: ["Coder"] },
    { key: "shop-base-url", name: "SHOP_BASE_URL", kind: "value", status: "saved", value: "shop.example", profiles: [] },
  ],
  recipes: { providers: [deepseek], services: [github] },
});
const agents: Agents = {
  agents: [
    { agent: "agents/builder", seat: { place: "writes", tools: {}, window: true }, stands: "team", quiet: false, profile: "coder", profile_name: "Coder" },
    { agent: "agents/researcher", seat: { place: "sees", tools: {}, window: true }, stands: "team", quiet: false, profile: "default", profile_name: "Default" },
  ],
};
const space = (answers: Record<string, unknown>): Space => ({ me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: (question: string) => ({ state: "fresh", answer: { value: answers[question], at: 1 } }), watch: () => () => undefined }, act: async () => ({}) }) as unknown as Space;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const answers = { [PROFILES]: profiles(), [VAULT]: vault(), [AGENTS]: agents };
const drawn = (what: ReactNode, more: Record<string, unknown> = {}) => renderToStaticMarkup(<SpaceContext value={space({ ...answers, ...more })}><TellingContext value={telling}>{what}</TellingContext></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

test("the profiles list shows each profile with its model, its services and who uses it", () => {
  const html = drawn(<Profiles onProfile={() => undefined} onPart={() => undefined} />);
  const plain = words(html);
  for (const part of ["Profiles", "What an agent gets", "2 profiles", "New profile", "Default", "Coder", "Code, files and GitHub.", "used by builder", "used by no agent", "Smart", "Fast", "GitHub", "SHOP_DB", "Agents get only their profile’s route and grants. No key is ever shown to an agent."]) expect(plain).toContain(part);
  expect(html).toContain("aria-label=\"Profile Coder\"");
  expect(plain).toContain("Give a profile in an agent’s Settings or when it is created.");
});

test("a profile whose key is missing says so, and only a manager may make one", () => {
  const lacking = { ...profiles(false), profiles: [fallback(), coder({ key_ready: false })] };
  const plain = words(drawn(<Profiles onProfile={() => undefined} onPart={() => undefined} />, { [PROFILES]: lacking }));
  expect(plain).toContain("Key not saved");
  expect(plain).not.toContain("New profile");
});

test("one profile shows its model, each grant and how it is given, its hosts and its agents", () => {
  const html = drawn(<ProfileDetail profile={coder()} mayManage onBack={() => undefined} onPart={() => undefined} />);
  const plain = words(html);
  for (const part of ["Coder", "Profile · used by 1 agent", "Code, files and GitHub.", "Smart", "Anthropic · claude-sonnet", "DeepSeek · deepseek-v4-pro", "Words may go to Anthropic, then DeepSeek if the first fails or runs out.", "Provider keys are added by the router; no agent holds them.", "GitHub", "Service", "Environment", "The agent gets the token as GITHUB_TOKEN in its environment. Reaches api.github.com.", "SHOP_DB", "Secret", "Tools only", "Only plugin and tool scripts get it as SHOP_DB; the agent never sees it.", "api.github.com", "shop.example", "builder", "Open Claude Code"]) expect(plain).toContain(part);
  expect(plain).toContain("A window agent is outside the wall: its hosts are a promise, not a fence.");
  expect(html).toContain("aria-label=\"Remove host shop.example from Coder\"");
  // A host that a grant brings is not removed from the profile on its own.
  expect(html).not.toContain("aria-label=\"Remove host api.github.com from Coder\"");
  expect(plain).toContain("Change in Models");
  expect(plain).toContain("Edit");
  expect(plain).toContain("Assign an agent");
});

// Scenario: agent-profiles: An agent is given a profile
test("only a manager gets the ways to change a profile, its grants, its hosts or its agents", () => {
  const plain = words(drawn(<ProfileDetail profile={coder()} mayManage={false} onBack={() => undefined} onPart={() => undefined} />));
  for (const part of ["Coder", "GitHub", "SHOP_DB", "builder"]) expect(plain).toContain(part);
  expect(plain).not.toContain("+ Add");
  expect(plain).not.toContain("+ Add a host");
  expect(plain).not.toContain("Assign an agent");
  expect(plain).not.toContain("Remove host shop.example");
  expect(plain).not.toContain("Edit profile");
});

// Scenario: agent-profiles: A preview has no values
test("a profile opens Claude Code or Codex by its route’s door, and only when its key is saved", () => {
  expect(words(drawn(<ProfileDetail profile={coder()} mayManage={false} onBack={() => undefined} onPart={() => undefined} />))).toContain("Open Claude Code");
  const openai = coder({ route: smart({ door: "openai", models: [{ provider: "openai", provider_name: "OpenAI", model: "gpt-5" }] }) });
  const plain = words(drawn(<ProfileDetail profile={openai} mayManage={false} onBack={() => undefined} onPart={() => undefined} />));
  expect(plain).toContain("Open Codex");
  expect(plain).not.toContain("Open Claude Code");
  const lacking = coder({ key_ready: false });
  const noKey = words(drawn(<ProfileDetail profile={lacking} mayManage={false} onBack={() => undefined} onPart={() => undefined} />));
  expect(noKey).toContain("A provider in this route has no key yet. Add it in Vault first.");
  expect(noKey).not.toContain("Open Claude Code");
});

test("Default is marked as the default, and a profile without a route says so", () => {
  const plain = words(drawn(<ProfileDetail profile={fallback()} mayManage onBack={() => undefined} onPart={() => undefined} />));
  expect(plain).toContain("Default profile");
  expect(plain).toContain("Fast");
  const none = words(drawn(<ProfileDetail profile={coder({ route: undefined, key_ready: false })} mayManage onBack={() => undefined} onPart={() => undefined} />));
  expect(none).toContain("No model route yet.");
});

test("a profile address that names none says so", () => {
  const plain = words(drawn(<Profiles at="nope" onProfile={() => undefined} onPart={() => undefined} />));
  expect(plain).toContain("There is no profile with that name.");
});

test("the profile menu names the profiles, with the one that is given marked", () => {
  const html = renderToStaticMarkup(<ProfileMenu at="coder" profiles={[fallback(), coder()]} canChange onChoose={() => undefined} />);
  expect(html).toContain("aria-label=\"Profile: Coder\"");
  expect(html).toContain("Coder");
  expect(renderToStaticMarkup(<ProfileMenu at="coder" profiles={[fallback(), coder()]} canChange={false} onChoose={() => undefined} />)).toBe("");
});

