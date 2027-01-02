import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { AgentCopy, WayBack } from "../../client/shapes.ts";
import { type Going, GoingContext } from "../using.tsx";
import { Choice, Joining, needsOne, whereOf } from "./back.tsx";

const copy = (more: Partial<AgentCopy> = {}): AgentCopy => ({ instance: "s-1", heard_at: new Date(Date.now() - 26 * 3_600_000).toISOString(), owner: "people/ana", computer: "laptop", nameless: false, holds: [{ instance: "s-1", task: "sys/tasks/a/offer", title: "Offer for Gull Point", until: "2026-12-30T10:00:00Z" }], may_replace: true, ...more });
const going = { link: (to: string) => ({ href: `/s/tea${to}`, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
const drawn = (one: React.ReactNode) =>
  renderToStaticMarkup(<GoingContext value={going}>{one}</GoingContext>)
    .replaceAll(/<[^>]+>/g, " ")
    .replaceAll(/\s+/g, " ");
const way: WayBack = { commit: 1, word: "7f3a", text: "Join the space “Tea” as writer.", until: new Date(Date.now() + 600_000).toISOString(), copy: copy() };

/// Scenario: agent-return: Half of the work
test("the line comes with what goes along, and with what can still be in the old window", () => {
  const words = drawn(<Joining way={way} name="writer" program="Claude Code" isOver={false} onAgain={() => undefined} onClose={() => undefined} />);
  for (const part of ["Paste this into a new Claude Code window", "Join the space “Tea” as writer.", "Waits for it", "Offer for Gull Point", "What it did not save here stays in the old window", "Not now"]) expect(words).toContain(part);
  // Windows without a name cannot be told apart, so all of them stop. That is said before anybody pastes the line.
  expect(drawn(<Joining way={{ ...way, copy: copy({ nameless: true, computer: "desk" }) }} name="writer" program={undefined} isOver={false} onAgain={() => undefined} onClose={() => undefined} />)).toContain("Every other window on desk then writes nothing more as writer.");
  const over = drawn(<Joining way={way} name="writer" program={undefined} isOver onAgain={() => undefined} onClose={() => undefined} />);
  expect(over).toContain("This line no longer works");
  expect(over).not.toContain("Join the space");
});

/// Scenario: agent-return: Nobody was chosen
/// Scenario: agent-return: Silence since yesterday
test("with two windows a person chooses, and reads when each was last heard and what it holds", () => {
  const nameless = copy({ instance: "cli-2", nameless: true, computer: "desk", holds: [] });
  const words = drawn(<Choice copies={[copy(), nameless]} onChoose={() => undefined} />);
  for (const part of ["On laptop", "last heard yesterday", "in the middle of", "Offer for Gull Point", "Every other window on desk"]) expect(words).toContain(part);
  expect(words).not.toMatch(/closed|works/);
  expect(whereOf(copy({ computer: undefined, owner: undefined } as never))).toBe("A window");
  expect(needsOne([copy()])).toBe(false);
  expect(needsOne([copy(), nameless])).toBe(true);
});
