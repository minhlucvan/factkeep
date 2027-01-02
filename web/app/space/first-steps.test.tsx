import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Agents } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { FirstSteps } from "./first-steps.tsx";

type Line = Agents["agents"][number];
const admin = (more: Partial<Line> = {}): Line => ({ agent: "agents/admin", approved: 1, seat: { place: "writes", window: false, runs: "plugins/dsh", tools: {} }, stands: "team", quiet: false, heard_at: "2026-02-06T09:00:00Z", job: "Helps the people of this space to begin, and keeps it in order.", ...more });
const waiting = (): Line => ({ agent: "agents/admin", waits: 1, seat: { place: "writes", window: true, tools: {} }, stands: "team", quiet: false, job: "Helps the people of this space to begin, and keeps it in order." });

const going = { place: { before: "/s/tea", path: "/pages", query: new URLSearchParams() }, link: (to: string) => ({ href: `/s/tea${to}`, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
const telling: Telling = { say: () => undefined, tell: () => undefined };
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/&amp;/g, "&").replaceAll(/\s+/g, " ");

function drawn({ adminLine = admin(), others = [], folders = [] }: { adminLine?: Line; others?: Line[]; folders?: { key: string; approved: boolean; pages: number }[] } = {}): string {
  const values: Record<string, unknown> = {
    "/v1/members {}": { members: [{ name: "people/ana", role: "manage" }, { name: "people/ben", role: "work" }] },
    "/v1/team/agents {}": { agents: [adminLine, ...others] },
    "/api/agents": { agents: [], more: false },
    "/v1/team/beginning {}": { is_new: true, folders },
  };
  const space = {
    me: { role: "manage", title: "Tea", name: "people/ana", workspace: "tea" },
    answers: { read: (question: string) => ({ state: "fresh", answer: { value: values[question], at: 1 } }), watch: () => () => undefined },
    words: { at: () => "", watch: () => () => undefined },
  } as unknown as Space;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <FirstSteps />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
}

/// Scenario: web-pages: The first steps point at admin's page
test("the first step leads to the page of admin for its Start, with no setup form, command, code or window link", () => {
  const html = drawn({ adminLine: waiting() });
  expect(html).toContain('href="/s/tea/agents/admin"');
  const plain = words(html);
  expect(plain).toContain("Start admin");
  for (const old of ["Set up admin", "Let it work in a window of my own", "factkeep runner setup", "Choose the Mac", "Answer there", "Yes, start admin"]) expect(plain).not.toContain(old);
});

test("when admin works by itself there is no second way to set it up in a window", () => {
  const plain = words(drawn({ adminLine: admin() }));
  expect(plain).toContain("admin works by itself on your Mac.");
  expect(plain).not.toContain("Let it work in a window of my own");
  expect(plain).not.toContain("Set up admin");
  expect(plain).not.toContain("runner setup");
});

test("an agent that has no yes leads from the list to its own page for its Start", () => {
  const researcher: Line = { agent: "agents/researcher", waits: 1, seat: { place: "sees", window: false, runs: "plugins/dsh", tools: {} }, stands: "team", quiet: false, job: "Finds answers in this space." };
  const html = drawn({ others: [researcher], folders: [{ key: "shop", approved: true, pages: 2 }] });
  expect(html).toContain('href="/s/tea/agents/researcher"');
  expect(words(html)).toContain("Start it");
  expect(words(html)).not.toContain("Read its handbook");
});
