import { expect, test } from "vitest";

import type { Agents, Beginning, Members } from "../../client/shapes.ts";
import { isPersonalSpace } from "./personal.ts";

const members = (...names: string[]): Members => ({ members: names.map((name) => ({ name, role: "manage" })) }) as Members;
const admin = { agent: "agents/admin", approved: 1, stands: "in", quiet: true, seat: { place: "writes", window: false, tools: {} } };
const agents = (...more: { agent: string; approved?: number; waits?: number; stands?: string }[]): Agents =>
  ({ agents: [admin, ...more.map((one) => ({ ...one, quiet: true, seat: { place: "sees", window: false, tools: {} } }))] }) as unknown as Agents;
const folders = (...more: { approved: boolean; pages: number }[]): Beginning["folders"] => more.map((one, at) => ({ key: `folder-${at}`, ...one }));

/// Scenario: first-day: A personal space has a calm side list
test("one person with only the built-in admin and no folder is personal", () => {
  expect(isPersonalSpace(members("people/ana"), agents(), folders())).toBe(true);
  // A folder that waits for its yes is not in step yet, so it is no team yet either.
  expect(isPersonalSpace(members("people/ana"), agents(), folders({ approved: false, pages: 3 }))).toBe(true);
  // An agent that stands out is no member of the team.
  expect(isPersonalSpace(members("people/ana"), agents({ agent: "agents/writer", stands: "out" }), folders())).toBe(true);
});

/// Scenario: first-day: A team space keeps its frame
test("another member, an added assistant or a folder in step makes it a full space", () => {
  expect(isPersonalSpace(members("people/ana", "people/bo"), agents(), folders())).toBe(false);
  expect(isPersonalSpace(members("people/ana"), agents({ agent: "agents/researcher", approved: 1, stands: "in" }), folders())).toBe(false);
  expect(isPersonalSpace(members("people/ana"), agents({ agent: "agents/researcher", waits: 1, stands: "in" }), folders())).toBe(false);
  expect(isPersonalSpace(members("people/ana"), agents(), folders({ approved: true, pages: 1 }))).toBe(false);
});

test("unknown answers do not claim a calm space", () => {
  expect(isPersonalSpace(undefined, agents(), folders())).toBe(false);
  expect(isPersonalSpace(members("people/ana"), undefined, folders())).toBe(false);
});