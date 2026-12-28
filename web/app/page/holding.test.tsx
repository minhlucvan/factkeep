import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Policy } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { AllHere, InTheTrash, StillHolds, WasThen } from "./holding.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const policy = (more: Partial<Policy> = {}): Policy => ({ key: "policies/travel", version: 3, title: "Travel", only_for: [], stands: "now", approved_by: "people/ana", approved_at: "2026-12-01T10:00:00Z", newer_waits: true, ...more });
const html = (part: ReactNode) => renderToStaticMarkup(<GoingContext value={going}>{part}</GoingContext>);
const words = (part: ReactNode) => html(part).replaceAll(/<[^>]+>/g, "");
const later: Partial<Policy> = { stands: "later", from: "2027-03-01" };

test("while a newer one waits, the approved one holds, with a link to it", () => {
  const shown = <StillHolds policy={policy()} me="people/ben" after="nothing" />;
  expect(words(shown)).toBe("Until a person says yes, the version that Ana approved holds.");
  expect(html(shown)).toMatch(/<a href="\/pages\/policies\/travel\?v=3">the version that <bdi>Ana<\/bdi> approved<\/a>/);
  expect(words(<StillHolds policy={policy()} me="people/ana" after="nothing" />)).toBe("Until a person says yes, the version that you approved holds.");
  expect(words(<StillHolds policy={policy({ approved_by: undefined })} me="people/ana" after="nothing" />)).toBe("Until a person says yes, the version that a person approved holds.");
});

test("a no to a newer one ends nothing", () => {
  expect(words(<StillHolds policy={policy({ newer_waits: false })} me="people/ben" after="no" />)).toBe("The version that Ana approved still holds.");
});

test("one that begins later says from when, and one that has ended holds nothing", () => {
  expect(words(<StillHolds policy={policy(later)} me="people/ben" after="nothing" />)).toBe("Until a person says yes, the version that Ana approved holds from 1 March 2027.");
  expect(words(<StillHolds policy={policy(later)} me="people/ben" after="no" />)).toBe("The version that Ana approved holds from 1 March 2027.");
  const over = policy({ stands: "ended" });
  expect(words(<StillHolds policy={over} me="people/ben" after="nothing" />)).toBe("");
  expect(words(<WasThen policy={over} version={3} />)).toBe("This is how the page was then.");
  expect(words(<InTheTrash policy={over} />)).toBe("This page is in the trash.");
});

test("in the trash, a policy holds until the yes to that", () => {
  expect(words(<InTheTrash policy={policy()} />)).toBe("This policy is in the trash, but it holds until a person says yes to that.");
  expect(words(<InTheTrash policy={undefined} />)).toBe("This page is in the trash.");
  // Until then it stands in the list of policies.
  expect(words(<AllHere policy={policy()} />)).toBe("Its versions are all here.");
  for (const other of [undefined, policy({ stands: "ended" })]) expect(words(<AllHere policy={other} />)).toBe("It is in no list, and its versions are all here.");
});

test("the version that holds is not one of the past", () => {
  expect(words(<WasThen policy={policy()} version={3} />)).toBe("This is the version that holds. A newer one waits for a yes.");
  expect(words(<WasThen policy={policy({ newer_waits: false })} version={3} />)).toBe("This is the version that holds. A person said no to a newer one.");
  expect(words(<WasThen policy={policy(later)} version={3} />)).toBe("This is the version that holds from 1 March 2027. A newer one waits for a yes.");
  expect(words(<WasThen policy={policy()} version={2} />)).toBe("This is how the page was then.");
  expect(words(<WasThen policy={undefined} version={3} />)).toBe("This is how the page was then.");
});
