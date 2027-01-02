import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Role } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { NewAgent } from "./new-agent.tsx";
import { filesOf, keyOf, PRESETS, programOfWith, WITH_CHOICES } from "./new.ts";

type Said = { agents?: string[]; words?: { name?: string; about?: string }; role?: Role };
const drawn = ({ agents = [], words = {}, role = "manage" }: Said, what = <NewAgent has={false} />): string => {
  const agentLines = agents.map((name) => ({ agent: `agents/${name}`, approved: 1, stands: "team", quiet: false, seat: { place: "writes", window: false, runs: "plugins/dsh", tools: {} } }));
  const values: Record<string, unknown> = {
    "/v1/team/agents {}": { agents: agentLines },
    "/v1/members {}": { members: [] },
    "/api/agents": { agents: [] },
    "/v1/offers": { offers: ["admin", "researcher", "writer", "builder"].map((name) => ({ name, about: "", handbook: "", writes: true })), plugins: [] },
  };
  const read = (question: string) => ({ state: "fresh", answer: { value: values[question], at: 1 } });
  const space = {
    me: { name: "people/ana", role, workspace: "tea" },
    answers: { read, watch: () => () => undefined },
    words: { at: (_: string, box: string) => words[box as "name" | "about"] ?? "", watch: () => () => undefined },
    watch: () => () => undefined,
    act: async () => ({}),
  } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{ say: () => undefined, tell: () => undefined } as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
const button = (html: string, name: string): string => new RegExp(`<button[^>]*>${name}</button>`).exec(html)?.[0] ?? "";

/// Scenario: agents-as-pages: A person writes what it should do
test("its handbook has the words of the person, and With decides what runs it", async () => {
  const draft = { name: "Shop Keeper", about: "Our orders.\nEach morning.", with: "claude-code" as const };
  const [handbook, seat] = await Promise.all(filesOf(draft).map(({ file }) => file.text()));
  expect(handbook).toContain("# shop-keeper\n\n## Role\n\nOur orders.\nEach morning.\n");
  expect(handbook).toContain("I approve nothing");
  expect(seat).toContain('place = "writes"\nwindow = true\n');
  expect(seat).not.toContain("runs");
  expect(programOfWith("claude-code")).toBe("claude-code");
  // Built-in is the one that works by itself, with the built-in harness.
  const builtinSeat = await filesOf({ ...draft, with: "built-in" })[1]!.file.text();
  expect(builtinSeat).toContain('place = "writes"\nwindow = false\nruns = "plugins/dsh"');
  expect(programOfWith("built-in")).toBeUndefined();
  // Cowork and Codex work in a window, and their program is written on the page.
  for (const withId of ["cowork", "codex"] as const) {
    expect(await filesOf({ ...draft, with: withId })[1]!.file.text()).toContain("window = true");
    expect(programOfWith(withId)).toBe(withId);
  }
  expect(programOfWith("another")).toBeUndefined();
});

test("without a name it is called after what it does", () => {
  expect(keyOf({ name: "", about: "Look after our releases" })).toBe("agents/releases");
  expect(keyOf({ name: " Zoë ", about: "Orders" })).toBe("agents/zoe");
  expect(keyOf({ name: "!", about: "the" })).toBe("agents/helper");
});

/// Scenario: agents-as-pages: Only one place to run
test("the form has the five words of With, and no choice of a computer or a cloud", () => {
  expect(WITH_CHOICES.map(({ name }) => name)).toEqual(["Built-in", "Claude Code", "Claude Cowork", "Codex", "Another"]);
  expect(WITH_CHOICES.map(({ says }) => says)).toEqual([
    "Works by itself. Asks for the DeepSeek key once if there is none.",
    "Works in its window. One click opens it with the prompt, or copies it.",
    "Works in its window, like Claude Code.",
    "Works in its window.",
    "Anything that can run a command or use MCP.",
  ]);
  const html = drawn({});
  expect(html).toContain("With: Built-in");
  expect(words(html)).not.toMatch(/Runs on|cloud|Member of|computer of|Mac/i);
});

/// Scenario: agents-as-pages: A ready one
test("presets that are not here are offered, and one that is here is not offered again", () => {
  const empty = drawn({});
  for (const preset of PRESETS) expect(words(empty)).toContain(`Add ${preset.name.toLowerCase()}`);
  expect(empty).toContain("One that I already have");
  const taken = drawn({ agents: ["researcher"] });
  expect(words(taken)).not.toContain("Add researcher");
  expect(words(taken)).toContain("Add writer");
  expect(words(taken)).toContain("Add builder");
});

/// Scenario: agents-as-pages: The presets add in one click
test("each preset has its own Add button, and presets add as Built-in", () => {
  const html = drawn({});
  for (const preset of PRESETS) {
    expect(button(html, `Add ${preset.id}`)).toContain("button main");
    expect(words(html)).toContain("Adds as Built-in");
  }
  expect(PRESETS.map(({ id }) => id)).toEqual(["researcher", "writer", "builder"]);
  expect(PRESETS[0]!.about).toBe("Finds answers in this space, and names the pages that they rest on.");
});

/// Scenario: agents-as-pages: Admin is not offered in the form
test("admin is already here and is never offered in the form", () => {
  const html = drawn({});
  expect(words(html)).toContain("admin is already in every space — it is not added a second time.");
  expect(words(html)).not.toContain("Add admin");
  expect(PRESETS.map(({ id }) => id)).not.toContain("admin");
  // Even when admin has no login yet.
  expect(words(drawn({ agents: [] }))).not.toContain("Add admin");
});

/// Scenario: agents-as-pages: No Profile in the form
test("the form asks for a name, what it takes care of and With, and never for a Profile", () => {
  const empty = drawn({});
  const plain = words(empty);
  for (const part of ["Name of the agent", "With", "Built-in", "Add agent", "Start from a preset — one click adds it", "or add your own"]) expect(plain).toContain(part);
  expect(empty).toContain('placeholder="What should it take care of?"');
  expect(empty).toContain('aria-label="With: Built-in"');
  expect(plain.toLowerCase()).not.toContain("profile");
  expect(plain).not.toContain("Let admin write");
  expect(plain).not.toContain("Bring it in");
  // A name and a line are both needed before Add agent works.
  expect(button(empty, "Add agent")).toContain("disabled");
  const filled = drawn({ words: { name: "Scout", about: "Watches prices" } });
  expect(button(filled, "Add agent")).not.toContain("disabled");
  expect(button(drawn({ words: { about: "Watches prices" } }), "Add agent")).toContain("disabled");
});

test("whoever only reads gets no form to fill in", () => {
  expect(drawn({ role: "read" })).not.toContain("textarea");
  expect(words(drawn({ role: "read" }))).toContain("You only read here");
});
