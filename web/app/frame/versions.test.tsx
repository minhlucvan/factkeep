import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { type Going, GoingContext, type Telling, TellingContext } from "../using.tsx";
import { OneVersion } from "./tools.tsx";

/// Scenario: page-editing: A person and an agent have the same name
test("the name for programs of an agent is one press away in its own line, and no words of its own", () => {
  const drawn = (by: object) =>
    renderToStaticMarkup(
      <TellingContext value={{} as Telling}>
        <GoingContext value={{ link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going}>
          <OneVersion one={{ version: 2, from: 2, by, at: "2026-12-01T10:00:00Z" }} to="/w/tea?v=2" isHere={false} />
        </GoingContext>
      </TellingContext>,
    );
  const agent = drawn({ agent: "agents/keeper" });
  expect(agent.replaceAll(/<[^>]+>/g, "")).toMatch(/^keeper \(agent\) changed the page/);
  expect(agent.replaceAll(/<[^>]+>/g, "")).not.toContain("agents/keeper");
  expect(agent).toContain('aria-label="Name for programs of keeper: agents/keeper"');
  expect(drawn({ person: "people/ana" })).not.toContain("<button");
});
