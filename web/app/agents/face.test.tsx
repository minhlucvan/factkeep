import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Tile } from "../../design/tile.tsx";
import { lookOf, lookOfAgent } from "../looks.ts";
import { propertiesOf, sent } from "./face.tsx";

const agent = "agents/keeper";
const dsh = { runs: "plugins/dsh" };

// Scenario: agents-as-pages: An agent with an icon of its own
test("the program is the icon, and goes into the corner of one that somebody chose", () => {
  expect(lookOfAgent({ agent, seat: dsh })).toEqual({ sign: "waves", tone: "blue" });
  const own = lookOfAgent({ agent, seat: dsh, look: { icon: "book", color: "yellow" } });
  expect(own).toEqual({ sign: "book", tone: "yellow", mark: "waves" });
  expect(renderToStaticMarkup(<Tile look={own} />)).toContain('class="corner"');
  expect(lookOfAgent({ agent, seat: { runs: "plugins/other" } }).sign).toBe("plug");
});

test("a window has the program that a person said, and a plugin counts more", () => {
  expect(lookOfAgent({ agent, seat: {}, program: "claude-code" }).sign).toBe("prompt");
  expect(lookOfAgent({ agent, seat: dsh, program: "codex" }).sign).toBe("waves");
  expect(lookOfAgent({ agent, seat: {}, program: "My own" }).sign).toBe("window");
});

// Scenario: agents-as-pages: Nobody said the program
test("without a program it has the sign of an agent, and nobody guesses", () => {
  const plain = lookOfAgent({ agent, seat: {} });
  expect(plain).toEqual({ sign: "agent", tone: "teal" });
  expect(renderToStaticMarkup(<Tile look={plain} />)).not.toContain("corner");
});

test("a colour alone keeps the program in sight, and no page gets the mark of one", () => {
  expect(sent({ icon: "waves", color: "pink" })).toEqual({ icon: "agent", color: "pink" });
  expect(sent({ icon: "cup" })).toEqual({ icon: "cup" });
});

// Scenario: agents-as-pages: A person makes a page there
test("a page in the space of an agent looks like a page, and only the agent like an agent", () => {
  expect(lookOf("agents/keeper", null).sign).toBe("agent");
  expect(lookOf("agents/keeper/notes", { icon: undefined } as never).sign).not.toBe("agent");
});

// Scenario: agent-profiles: The agent page shows its profile
test("an agent's properties name its profile and its route, and the Settings tab leaves that row to the way that changes it", () => {
  const seat = { place: "writes" as const, window: true, tools: {} };
  const props = propertiesOf(
    { seat, program: "claude-code", profile: "coder", profile_name: "Coder" },
    { name: "Coder", route: { key: "smart", name: "Smart", door: "anthropic", models: [], profiles: [] } },
  );
  const row = props.find((one) => one.id === "profile");
  expect(row).toBeDefined();
  const html = renderToStaticMarkup(<span>{row?.value}</span>);
  expect(html).toContain("Coder");
  expect(html).toContain("Smart");
  expect(propertiesOf({ seat, profile: "coder", profile_name: "Coder" }, null).some((one) => one.id === "profile")).toBe(false);
  expect(propertiesOf({ seat, profile: "coder", profile_name: "Coder" }).find((one) => one.id === "profile")).toBeDefined();
});
