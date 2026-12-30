import { expect, test } from "vitest";

import type { PluginLine } from "../../client/shapes.ts";
import { agentLine, loginLine } from "../coming-in.ts";
import { whenAsks } from "../when-asks.ts";
import { howEnded, pluginCard } from "./lines.ts";

/// Scenario: web-frame: Invite in one window
test("the lines to copy name the space, because a computer logs in to one of them", () => {
  expect(loginLine("https://facts.example.com", "tea")).toBe("factkeep login https://facts.example.com/s/tea");
  expect(agentLine("https://facts.example.com", "tea")).toContain("factkeep login https://facts.example.com/s/tea");
});

const made = (state: string, version = 1) => ({ version, state, by: "ana", at: "2026-01-12T09:00:00Z", files: [], bundle: { name: "weather", version: "1", protocol: 1, tools: { frost: { about: "Says whether it freezes tonight.", reads: ["beds", "trials"] }, rain: { about: "Says how much rain fell.", reads: ["beds"] } }, triggers: {} } });
const line = (...states: string[]) => ({ key: "plugins/weather", versions: states.map((state, at) => made(state, at + 1)), answered: 3, failed: 0, open: 0, last: [], triggers: {}, seen: null }) as unknown as PluginLine;

/// Scenario: web-frame: Plugins as cards
test("a plugin says in words what it does, what it may read, and whether it answers", () => {
  expect(pluginCard(line("approved"))).toMatchObject({ name: "Weather", says: "Says whether it freezes tonight.", reads: ["beds", "trials"], isOn: true, waits: undefined });
  expect(pluginCard(line("approved", "waiting"))).toMatchObject({ isOn: true, waits: 2 });
  expect(pluginCard(line("waiting"))).toMatchObject({ isOn: false, waits: 1 });
  expect(pluginCard(line("refused"))).toMatchObject({ isOn: false, waits: undefined });
});

test("one that cannot be read still has its name, and says why", () => {
  const lost = { ...line(), problem: "plugin.toml has no name" };
  expect(pluginCard(lost)).toMatchObject({ name: "Weather", says: "plugin.toml has no name", reads: [], isOn: false });
});

/// Scenario: web-frame: A plugin that stopped by itself
test("a plugin says when it asks by itself, and how its questions ended", () => {
  expect(whenAsks({ on: "time", at: "06:00" })).toBe("Every day at 06:00 UTC");
  expect(whenAsks({ on: "changed", scope: "shop/orders" })).toBe("When something changes in Shop / Orders");
  expect(whenAsks({ on: "approved", scope: "shop" })).toBe("When a person says yes to something in Shop");
  expect([{ stage: "done" }, { stage: "done", refused: true }, { stage: "dropped" }, { stage: "claimed" }, { stage: "ready" }].map((one) => howEnded(one as Parameters<typeof howEnded>[0]))).toEqual(["Answered", "The answer was refused", "Failed", "In work", "Open"]);
});
