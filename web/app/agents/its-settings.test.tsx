import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Agents, ProfileView, ProfilesView, Role, RouteView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import type { One } from "../people/index.tsx";
import { SpaceContext, TellingContext, type Telling } from "../using.tsx";
import { ItsSettings } from "./its-settings.tsx";

const route = (over: Partial<RouteView> = {}): RouteView => ({ key: "smart", name: "Smart", door: "anthropic", models: [{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }], profiles: ["Coder"], ...over });
const coder = (over: Partial<ProfileView> = {}): ProfileView => ({ key: "coder", name: "Coder", about: "Code and GitHub.", route: route(), grants: [], hosts: [], agents: ["agents/builder"], is_default: false, key_ready: true, ...over });
const profiles = (mayManage = true, one: ProfileView = coder()): ProfilesView => ({ may_manage: mayManage, profiles: [one] });
const line = (over: Partial<Agents["agents"][number]> = {}): Agents["agents"][number] => ({ agent: "agents/builder", approved: 1, seat: { place: "writes", tools: {}, window: true }, program: "claude-code", stands: "team", quiet: false, profile: "coder", profile_name: "Coder", ...over });
const one = (over: Partial<Agents["agents"][number]> = {}): One => ({ name: "agents/builder", role: "work" as Role, line: line(over) });
const space = { me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: () => ({ state: "asking" }), watch: () => () => undefined }, act: async () => ({}) } as unknown as Space;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const drawn = (who: One, more: { profile?: ProfileView; profiles?: ProfilesView } = {}) =>
  renderToStaticMarkup(<SpaceContext value={space}><TellingContext value={telling}><ItsSettings one={who} run={undefined} runs={undefined} asked={[]} profile={more.profile ?? coder()} profiles={more.profiles ?? profiles()} onTrial={undefined} /></TellingContext></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

// Scenario: agent-profiles: The agent page shows its profile
test("an agent’s settings name its profile and its route, and a manager can give it another", () => {
  const html = drawn(one(), { profile: coder(), profiles: profiles(true) });
  const plain = words(html);
  for (const part of ["Profile", "Coder", "Smart", "Model key", "Saved. The router adds it to model calls; the agent never sees it.", "In a window", "Open Claude Code"]) expect(plain).toContain(part);
  expect(html).toContain("aria-label=\"Profile: Coder\"");
});

test("a person who may not manage sees the profile but no way to change it", () => {
  const html = drawn(one(), { profile: coder(), profiles: profiles(false) });
  const plain = words(html);
  expect(plain).toContain("Coder");
  expect(plain).toContain("Smart");
  expect(plain).not.toContain("Profile: Coder");
  expect(plain).not.toContain("Assign");
});

test("a runner agent has no window to open, and a missing key is said plainly", () => {
  const runner = one({ program: undefined, seat: { place: "writes", tools: {}, window: false, runs: "plugins/dsh" } });
  const plain = words(drawn(runner, { profile: coder({ key_ready: false }), profiles: profiles(true, coder({ key_ready: false })) }));
  expect(plain).toContain("Coder");
  expect(plain).toContain("A provider in its route has no key yet. Add it in Vault.");
  expect(plain).not.toContain("Open Claude Code");
  expect(plain).not.toContain("In a window");
});

// Scenario: agent-profiles: A window launch env carries the profile key, not the provider key
test("a window agent opens the program that its profile’s door speaks, and only when its key is saved", () => {
  const codex = one({ program: "codex" });
  const open = words(drawn(codex, { profile: coder({ route: route({ door: "openai" }) }), profiles: profiles(true, coder({ route: route({ door: "openai" }) })) }));
  expect(open).toContain("Open Codex");
  expect(open).not.toContain("Open Claude Code");
  const noKey = words(drawn(one(), { profile: coder({ key_ready: false }), profiles: profiles(true, coder({ key_ready: false })) }));
  expect(noKey).not.toContain("Open Claude Code");
});

