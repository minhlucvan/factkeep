import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Tile } from "../../design/tile.tsx";
import { lookOf, lookOfAgent } from "../looks.ts";
import { propertiesOf, sent } from "./face.tsx";

const agent = "agents/keeper";
const dsh = { runs: "plugins/dsh" };

/// Scenario: agents-as-pages: An agent with an icon of its own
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

/// Scenario: agents-as-pages: Nobody said the program
test("without a program it has the sign of an agent, and nobody guesses", () => {
  const plain = lookOfAgent({ agent, seat: {} });
  expect(plain).toEqual({ sign: "agent", tone: "teal" });
  expect(renderToStaticMarkup(<Tile look={plain} />)).not.toContain("corner");
});

test("a colour alone keeps the program in sight, and no page gets the mark of one", () => {
  expect(sent({ icon: "waves", color: "pink" })).toEqual({ icon: "agent", color: "pink" });
  expect(sent({ icon: "cup" })).toEqual({ icon: "cup" });
});

/// Scenario: agents-as-pages: A person makes a page there
test("a page in the space of an agent looks like a page, and only the agent like an agent", () => {
  expect(lookOf("agents/keeper", null).sign).toBe("agent");
  expect(lookOf("agents/keeper/notes", { icon: undefined } as never).sign).not.toBe("agent");
});

const wordsOf = (props: ReturnType<typeof propertiesOf>): string =>
  renderToStaticMarkup(
    <span>
      {props.map((one) => (
        <span key={one.id}>
          {one.name} {one.value}
        </span>
      ))}
    </span>,
  )
    .replaceAll(/<[^>]+>/g, " ")
    .replaceAll(/\s+/g, " ");

/// Scenario: agents-as-pages: With is on every agent
test("the page says With for every agent: Built-in, each program, or Another", () => {
  const seat = { place: "writes" as const, window: true, tools: {} };
  const builtin = { ...seat, window: false, runs: "plugins/dsh" };
  expect(wordsOf(propertiesOf({ seat, program: "claude-code" }, "Fast"))).toContain("With Claude Code");
  expect(wordsOf(propertiesOf({ seat, program: "cowork" }, "Fast"))).toContain("With Claude Cowork");
  expect(wordsOf(propertiesOf({ seat, program: "codex" }, "Fast"))).toContain("With Codex");
  expect(wordsOf(propertiesOf({ seat, program: undefined }, "Fast"))).toContain("With Another");
  // A plugin that runs it says Built-in, and so does admin before its yes.
  expect(wordsOf(propertiesOf({ seat: builtin, program: undefined }, "Fast"))).toContain("With Built-in");
  expect(wordsOf(propertiesOf({ seat, program: undefined }, "Fast", true))).toContain("With Built-in");
  expect(wordsOf(propertiesOf({ seat: { ...seat, window: false, runs: "plugins/other" } }, "Fast"))).toContain("With Another");
  // No Profile row anywhere.
  expect(wordsOf(propertiesOf({ seat, program: "claude-code" }, "Fast")).toLowerCase()).not.toContain("profile");
});

/// Scenario: agent-profiles: The agent page shows its model and access
test("an agent's properties name its program and its model, and the Settings tab leaves the model row to the section that changes it", () => {
  const seat = { place: "writes" as const, window: true, tools: {} };
  const props = propertiesOf({ seat, program: "claude-code" }, "Fast");
  expect(props.find((one) => one.id === "with")).toBeDefined();
  const row = props.find((one) => one.id === "model");
  expect(row).toBeDefined();
  const html = renderToStaticMarkup(<span>{row?.value}</span>);
  expect(html).toContain("Fast");
  expect(html.toLowerCase()).not.toContain("profile");
  expect(propertiesOf({ seat, program: "claude-code" }, null).some((one) => one.id === "model")).toBe(false);
  expect(propertiesOf({ seat, program: "claude-code" }, undefined).some((one) => one.id === "model")).toBe(false);
});
