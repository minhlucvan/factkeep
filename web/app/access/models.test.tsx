import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { ModelsView, Recipe, RouteView, VaultView } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { MODELS } from "../questions.ts";
import { SpaceContext, TellingContext, type Telling } from "../using.tsx";
import { Models, RouteCard } from "./models.tsx";

const recipe = (over: Partial<Recipe> & Pick<Recipe, "key" | "name" | "kind">): Recipe => ({ about: "About this one.", ...over });
const deepseek = recipe({ key: "deepseek", name: "DeepSeek", kind: "model", protocol: "anthropic", models: ["deepseek-flash", "deepseek-v4-pro"] });
const route = (over: Partial<RouteView> = {}): RouteView => ({ key: "fast", name: "Fast", door: "anthropic", models: [{ provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-flash" }], agents: ["builder"], default: false, ...over });
const defaultModel = (): RouteView => route({ key: "default", name: "Default model", agents: [], default: true });
const view = (mayManage = true, routes: RouteView[] = [route()]): ModelsView => ({
  router: "local",
  may_manage: mayManage,
  default_model: defaultModel(),
  routes,
  providers: [{ key: "deepseek", name: "DeepSeek", recipe: "deepseek", status: "saved", models: ["deepseek-flash", "deepseek-v4-pro"] }],
  usage: { tokens: 148200, calls: 24, by_route: [{ name: "Fast", tokens: 100000, calls: 10 }], by_agent: [{ name: "builder", tokens: 148200, calls: 24 }] },
});
const vault: VaultView = { where: "keychain", may_manage: true, entries: [], recipes: { providers: [deepseek], services: [] } };
const space = (models: ModelsView): Space => ({ me: { name: "people/ana", role: "manage", workspace: "tea" }, answers: { read: (question: string) => ({ state: "fresh", answer: { value: question === MODELS ? models : vault, at: 1 } }), watch: () => () => undefined }, act: async () => ({}) }) as unknown as Space;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const drawn = (models: ModelsView) => renderToStaticMarkup(<SpaceContext value={space(models)}><TellingContext value={telling}><Models /></TellingContext></SpaceContext>);
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");

/// Scenario: model-router: A route is added
test("Models shows its default model, its routes with their door, their models, and where the words may go", () => {
  const html = drawn(view());
  const plain = words(html);
  for (const part of ["Models", "Router on this Mac", "Model", "Default model", "DeepSeek · deepseek-flash", "Words may go to DeepSeek.", "Every agent uses it unless it picks another.", "+ Another model", "Fast", "1 agent", "Providers", "Key saved", "2 models · deepseek-flash, deepseek-v4-pro", "+ Add a provider"]) expect(plain).toContain(part);
  expect(plain).toContain("Provider keys never reach an agent. A route falls back when a model fails or runs out.");
  expect(plain).toContain("Edit");
  expect(html).toContain("aria-label=\"Edit route Fast\"");
  expect(html).toContain("aria-label=\"DeepSeek provider\"");
  expect(plain.toLowerCase()).not.toContain("profile");
});

/// Scenario: model-router: Usage is counted per route and agent
test("Models says what was used today, in all and by route and agent", () => {
  const plain = words(drawn(view()));
  for (const part of ["Today: 148,200 tokens · 24 calls.", "Limits stay with the computer or account.", "Route Fast: 100,000 tokens · 10 calls", "Agent builder: 148,200 tokens · 24 calls"]) expect(plain).toContain(part);
});

test("only a manager gets the ways to change the default model, routes and providers", () => {
  const plain = words(drawn(view(false)));
  expect(plain).toContain("Fast");
  expect(plain).toContain("Key saved");
  expect(plain).not.toContain("+ Another model");
  expect(plain).not.toContain("+ Add a provider");
  expect(plain).not.toContain("Change the default model");
  expect(plain).not.toContain("Edit route Fast");
  expect(plain).not.toContain("DeepSeek provider");
});

test("a route says when it falls back, and what each model is tried for", () => {
  const two = route({ key: "smart", name: "Smart", models: [{ provider: "anthropic", provider_name: "Anthropic", model: "claude-sonnet" }, { provider: "deepseek", provider_name: "DeepSeek", model: "deepseek-v4-pro" }], agents: ["builder"] });
  const html = renderToStaticMarkup(<RouteCard route={two} canManage={false} />);
  const plain = words(html);
  expect(plain).toContain("Anthropic · claude-sonnet");
  expect(plain).toContain("DeepSeek · deepseek-v4-pro");
  expect(plain).toContain("Words may go to Anthropic, then DeepSeek if the first fails or runs out.");
  expect(plain).toContain("1 agent");
  expect(plain).not.toContain("Edit route");
});
