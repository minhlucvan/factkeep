import { renderToStaticMarkup } from "react-dom/server";
import { beforeAll, expect, test, vi } from "vitest";

import type { AgentSetup } from "../../client/shapes.ts";
import { GoingContext, SpaceContext, type Going } from "../using.tsx";
import { InOrder } from "./set-up.tsx";
import { commandOf, costOf, partsOf, stageOf, tokensInWords } from "./setup.ts";
import { setupAddress } from "../words.ts";

const uses = { tokens: 0, tokens_per_day: 5_000_000, minutes: 240, starts_per_day: 50, memory_mb: 2048, disk_mb: 10_240 };
const setup = (more: Partial<AgentSetup> = {}): AgentSetup => ({ agent: "agents/admin", version: 1, approved: 1, runs: false, handbook: null, computer: null, uses: null, ...more });

beforeAll(() => void vi.stubGlobal("location", { origin: "http://127.0.0.1:4600" }));

const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
function drawn(one: AgentSetup, isIn = false): string {
  const going = { place: { before: "/s/tea", path: "/agents/admin", query: new URLSearchParams("setup") }, link: (to: string) => ({ href: `/s/tea${to}`, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const space = { me: { name: "people/ana", role: "manage" }, words: { at: () => "", watch: () => () => undefined, type: () => undefined } } as never;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <InOrder agent={one.agent} setup={one} stage={stageOf(one, isIn)} onLetIn={() => undefined} />
      </GoingContext>
    </SpaceContext>,
  );
}

// Scenario: built-in-agents: The first setup
test("before the yes a person reads where the pages go, and the limit in tokens and money", () => {
  const html = words(drawn(setup({ uses, computer: "Office Mac" })));
  for (const part of ["Office Mac is in.", "The pages that it reads are sent to DeepSeek", "5 million tokens, at most 6 USD", "On that Mac only", "Yes, start admin", "Read its handbook", "Let it work in a window of my own"]) expect(html).toContain(part);
});

test("each step has its own words, and only the last one has the yes", () => {
  const first = words(drawn(setup()));
  expect(first).toContain("factkeep runner setup agents/admin http://127.0.0.1:4600/s/tea");
  expect(first).toContain("this page never sees it");
  const second = words(drawn(setup(), true));
  expect(second).toContain("Go on in Terminal. Four short questions");
  for (const html of [first, second]) expect(html).not.toContain("Yes, start admin");
});

test("what the computer told counts, also after a reload", () => {
  expect(stageOf(setup(), false)).toBe("mac");
  expect(stageOf(setup(), true)).toBe("answers");
  expect(stageOf(setup({ uses }), false)).toBe("yes");
  expect(stageOf(setup({ uses, runs: true }), false)).toBe("works");
  // A person can say yes under Today before any Mac is there. Then the Mac is what is missing.
  expect(stageOf(setup({ runs: true }), false)).toBe("mac");
  // A newer handbook that waits needs its yes again, and one that nobody approved never had one.
  expect(stageOf(setup({ uses, runs: true, version: 2 }), false)).toBe("yes");
  expect(stageOf(setup({ uses, runs: true, approved: null }), false)).toBe("yes");
});

test("the cost is rounded up, and the addresses are those that the pages have", () => {
  expect([5_000_000, 2_000_000, 800_000, 1].map(costOf)).toEqual(["6 USD", "2.40 USD", "0.96 USD", "0.01 USD"]);
  expect([5_000_000, 800_000].map(tokensInWords)).toEqual(["5 million", "800,000"]);
  expect([setupAddress("agents/admin"), setupAddress("agents/admin", "window")]).toEqual(["/agents/admin?setup", "/agents/admin?setup=window"]);
  expect(commandOf("agents/admin", "https://facts.example.com")).toBe("factkeep runner setup agents/admin https://facts.example.com");
});

test("a handbook that is no page yet can be read", () => {
  expect(partsOf("# admin\n\n## Role\n\nI look\nthrough it.\n\n- I ask **first**.\n- I use `find`.\n")).toEqual([
    { shape: "heading", lines: ["Role"] },
    { shape: "words", lines: ["I look", "through it."] },
    { shape: "list", lines: ["I ask first.", "I use find."] },
  ]);
});
