import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Role } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { NewAgent } from "./new-agent.tsx";
import { filesOf, keyOf } from "./new.ts";

type Said = { admin?: object; words?: string; role?: Role };
const drawn = ({ admin, words = "", role = "manage" }: Said, what: ReactNode): string => {
  const agents = admin ? [{ agent: "agents/admin", approved: 1, stands: "team", quiet: false, ...admin }] : [];
  const values: Record<string, unknown> = {
    "/v1/team/agents {}": { agents },
    "/v1/members {}": { members: [] },
    "/api/agents": { agents: [] },
    "/v1/profiles": {
      may_manage: role === "manage",
      profiles: [
        { key: "default", name: "Default", about: "A model only.", grants: [], hosts: [], agents: [], is_default: true, key_ready: true },
        { key: "coder", name: "Coder", about: "Code and GitHub.", grants: [], hosts: [], agents: [], is_default: false, key_ready: true },
      ],
    },
  };
  const offers = { offers: ["admin", "researcher", "writer"].map((name) => ({ name, about: "", handbook: "", writes: true })), plugins: [] };
  const read = (question: string) => ({ state: "fresh", answer: { value: values[question] ?? (question.includes("offer") ? offers : { members: [], agents }) } });
  const space = { me: { name: "people/ana", role, workspace: "tea" }, answers: { read, watch: () => () => undefined }, words: { at: (_: string, box: string) => (box === "about" ? words : ""), watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};
const page = <NewAgent has={false} />;

// Scenario: agents-as-pages: A person writes what it should do
test("its handbook has the words of the person, and never lets it say yes", async () => {
  const draft = { name: "Shop Keeper", about: "Our orders.\nEach morning.", program: "claude-code" as const };
  const [handbook, seat] = await Promise.all(filesOf(draft).map(({ file }) => file.text()));
  expect(handbook).toContain("# shop-keeper\n\n## Role\n\nOur orders.\nEach morning.\n");
  expect(handbook).toContain("I approve nothing");
  expect(seat).toContain('place = "writes"\nwindow = true\n');
  expect(seat).not.toContain("runs");
  expect(await filesOf({ ...draft, program: "plugins/dsh" as const })[1]!.file.text()).toContain('window = false\nruns = "plugins/dsh"');
});

test("without a name it is called after what it does", () => {
  expect(keyOf({ name: "", about: "Look after our releases" })).toBe("agents/releases");
  expect(keyOf({ name: " Zoë ", about: "Orders" })).toBe("agents/zoe");
  expect(keyOf({ name: "!", about: "the" })).toBe("agents/helper");
});

// Scenario: agents-as-pages: Only one place to run
test("the page has the choice of the program, and none that does not exist", () => {
  const html = drawn({}, page);
  expect(html).toContain("With: Claude Code");
  expect(html).not.toMatch(/Runs on|cloud|Member of/i);
});

// Scenario: agents-as-pages: A ready one
test("an empty page offers ready ones that are not here yet, and one that a person has", () => {
  const html = drawn({ admin: { seat: {} } }, page);
  expect(html).toContain("see=agents%2Fresearcher");
  expect(html).toContain("see=agents%2Fwriter");
  expect(html).not.toContain("see=agents%2Fadmin");
  expect(html).toContain("One that I already have");
  expect(html).not.toContain("Bring it in");
  expect(drawn({ admin: { seat: {} }, words: "Orders" }, page)).not.toContain("see=agents");
});

test("admin is offered only where it can write a handbook", () => {
  const says = (said: Said) => drawn({ words: "Our orders", ...said }, page).includes("Let admin write");
  expect(says({ admin: { seat: {} } })).toBe(true);
  expect(says({})).toBe(false);
  expect(says({ admin: { seat: { runs: "plugins/dsh" } } })).toBe(false);
  expect(says({ admin: { seat: {}, stands: "out" } })).toBe(false);
  expect(says({ admin: { seat: {} }, role: "work" })).toBe(false);
});

test("whoever only reads gets no page to fill in", () => {
  expect(drawn({ role: "read" }, page)).not.toContain("textarea");
});

// Scenario: agent-profiles: A new agent gets Default
test("a new agent is given Default, and only a manager may pick another profile", () => {
  const manage = drawn({}, page);
  expect(manage).toContain("Profile");
  expect(manage).toContain("Default");
  expect(manage).toContain('aria-label="Profile: Default"');
  const work = drawn({ role: "work" }, page);
  expect(work).toContain("Default");
  expect(work).not.toContain('aria-label="Profile: Default"');
});
