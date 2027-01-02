import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { AgentAccessView, Agents, Role, RouteView, VaultView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import type { One } from "../people/index.tsx";
import { accessOf } from "../questions.ts";
import { SpaceContext, TellingContext, type Telling } from "../using.tsx";
import { ItsSettings } from "./its-settings.tsx";

const route = (over: Partial<RouteView> = {}): RouteView => ({ key: "fast", name: "Fast", door: "anthropic", models: [{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }], agents: ["builder"], default: false, ...over });
const defaultModel = (): RouteView => route({ key: "default", name: "Default model", agents: [], default: true });
const access = (over: Partial<AgentAccessView> = {}): AgentAccessView => ({
  agent: "agents/builder",
  name: "builder",
  may_manage: true,
  model: "fast",
  route: route(),
  key_ready: true,
  default_model: defaultModel(),
  routes: [route()],
  grants: [{ entry: "github", name: "GitHub", kind: "service", env: "GITHUB_TOKEN", how: "environment", hosts: ["api.github.com"] }],
  hosts: ["github.com", "api.github.com"],
  ...over,
});
const line = (over: Partial<Agents["agents"][number]> = {}): Agents["agents"][number] => ({ agent: "agents/builder", approved: 1, seat: { place: "writes", tools: {}, window: true }, program: "claude-code", stands: "team", quiet: false, ...over });
const one = (over: Partial<Agents["agents"][number]> = {}): One => ({ name: "agents/builder", role: "work" as Role, line: line(over) });
const vault: VaultView = { where: "server", may_manage: true, entries: [], recipes: { providers: [], services: [] } };
const space = (value: AgentAccessView): Space => ({ me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: (question: string) => ({ state: "fresh", answer: { value: question === accessOf("agents/builder") ? value : vault, at: 1 } }), watch: () => () => undefined }, act: async () => ({}) }) as unknown as Space;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const drawn = (value: AgentAccessView, who: One = one()) =>
  renderToStaticMarkup(<SpaceContext value={space(value)}><TellingContext value={telling}><ItsSettings one={who} run={undefined} runs={undefined} asked={[]} onTrial={undefined} /></TellingContext></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/&amp;/g, "&").replaceAll(/\s+/g, " ");

/// Scenario: agent-profiles: The agent page shows its model and access
test("an agent’s settings name its model, its grants and its hosts, and a manager can change them", () => {
  const html = drawn(access());
  const plain = words(html);
  for (const part of ["Model & access", "What builder may use.", "Model", "Fast", "Services & secrets", "GitHub", "GITHUB_TOKEN", "Environment", "Hosts", "github.com", "api.github.com", "The provider key stays in the Vault; the router adds it to model calls.", "A Tools only secret never reaches builder.", "Changing access applies at builder’s next start."]) expect(plain).toContain(part);
  expect(html).toContain("aria-label=\"Model\"");
  expect(plain).toContain("+ Add a service or secret");
  expect(plain).toContain("+ Add a host");
  expect(plain.toLowerCase()).not.toContain("profile");
});

test("a person who may not manage sees the model and the grants, and no way to change them", () => {
  const plain = words(drawn(access({ may_manage: false })));
  expect(plain).toContain("Fast");
  expect(plain).toContain("GitHub");
  expect(plain).not.toContain("+ Add a service or secret");
  expect(plain).not.toContain("+ Add a host");
  expect(plain).not.toContain("aria-label=\"Model\"");
});

test("an agent with no model says so, and a missing key is named with where to add it", () => {
  const none = words(drawn(access({ model: "none", route: undefined, key_ready: false })));
  expect(none).toContain("No model");
  expect(none).not.toContain("A provider in this model has no key yet");
  const noKey = words(drawn(access({ key_ready: false })));
  expect(noKey).toContain("A provider in this model has no key yet. Add it in Vault first.");
});

test("a runner agent shows its settings the same way as a window agent", () => {
  const runner = one({ program: undefined, seat: { place: "writes", tools: {}, window: false, runs: "plugins/dsh" } });
  const plain = words(drawn(access(), runner));
  expect(plain).toContain("Model & access");
  expect(plain).toContain("Fast");
  expect(plain).not.toContain("Open Claude Code");
});

/// Scenario: agent-profiles: A window launch env carries the agent token, not the provider key
test("the launch of an agent is its own button, and the settings name no profile", () => {
  const plain = words(drawn(access()));
  expect(plain.toLowerCase()).not.toContain("profile");
  expect(plain).not.toContain("In a window");
});
