import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { KindList, MyTasks, Today } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import { Need } from "./brief-window.tsx";
import { OneAgent } from "./logins/index.tsx";
import { KindsPage } from "./kinds/index.tsx";
import { NewJob } from "./new-job.tsx";
import { KINDS } from "./questions.ts";
import { Activity, Journal, Tasks, Tips, Trust } from "./rest/index.tsx";
import { Invites } from "./settings/invite.tsx";
import { needsItsPage, Why } from "./today/review.tsx";
import { Rest, YourDay } from "./today/today.tsx";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "./using.tsx";

const kinds: KindList = { kinds: [], sets: [{ name: "An agency", icon: "people", kinds: ["Client"] }], writes: true };
const inSpace = (what: ReactNode): string => {
  const read = (question: string) => (question === KINDS ? { answer: { at: 1, value: kinds } } : {});
  const space = { me: { name: "people/ana", role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

// Whoever opens these every day knows what they are.
test("no line explains a page of the app", () => {
  const all = { Tasks: <Tasks query={new URLSearchParams()} />, Journal: <Journal by={null} isByKind={false} />, Activity: <Activity />, Tips: <Tips scope="" />, Mandates: <Trust query={new URLSearchParams("mandates")} />, Kinds: <KindsPage /> };
  for (const [name, page] of Object.entries(all)) {
    const html = inSpace(page);
    expect(html, name).toContain(`<bdi>${name}</bdi>`.slice(5, -6));
    expect(html, name).not.toMatch(/All tasks of all pages|Everything that happened|The last change of each|What agents learned|What agents may do without asking|What your business|Drag a card|opens its page/);
  }
});

test("a set of kinds is no button that always stands there", () => {
  const html = inSpace(<KindsPage />);
  expect(html).toContain("New kind");
  expect(html).not.toContain("Ready-made");
  expect(html).toContain('aria-label="More"');
});

test("the box for what a person needs suggests nothing", () => {
  for (const box of [<Need key="need" below="" onAsked={() => undefined} />, <NewJob key="job" below="" />]) {
    const html = inSpace(box);
    expect(html).toContain('aria-label="What do you need?"');
    expect(html).not.toMatch(/An open day|A guide for new people/);
  }
});

const nothing: MyTasks = { this_week: [], this_week_total: 0, later: [], later_total: 0, asked: [], asked_total: 0, done: [] } as unknown as MyTasks;
test("a part of Today that has nothing is not there", () => {
  expect(inSpace(<YourDay mine={nothing} why={undefined} />)).toBe("");
  expect(inSpace(<Rest day={{} as Today} decides />)).toBe("");
  // That something cannot be read is said.
  expect(inSpace(<Rest day={{ unreadable: [{}] } as unknown as Today} decides />)).toContain("1 of what belongs here cannot be read.");
});

test("that a key was made by hand is said once", () => {
  const agent = { key: "agents/penna", version: 1, by_hand: true, works: [], works_total: 0 } as unknown as Parameters<typeof OneAgent>[0]["agent"];
  expect(inSpace(<OneAgent agent={agent} />)).toContain("Its key was made by hand.");
  expect(inSpace(<OneAgent agent={agent} hasKeys />)).not.toContain("by hand");
});

test("what nobody can press is not offered to whoever invites", () => {
  const html = inSpace(<Invites all={[]} isManager={false} onClose={() => undefined} onAsk={() => undefined} onCopy={() => undefined} />);
  expect(html).toContain("An agent you already have");
  expect(html).not.toMatch(/admin has to be in the team|Only who may manage/);
});

test("what a yes touches is told only if there is something", () => {
  const one = { key: "fairs/spring", version: 1, reaches: [], reaches_total: 0 } as unknown as Parameters<typeof Why>[0]["one"];
  expect(inSpace(<Why one={one} />)).not.toContain("Touches");
  expect(inSpace(<Why one={{ ...one, reaches: [{ key: "fairs/plan", version: 1 }], reaches_total: 1 }} />)).toContain("Touches");
  expect([needsItsPage(one, undefined), needsItsPage({ ...one, before: 2 }, undefined), needsItsPage({ ...one, asks: "trash" }, undefined), needsItsPage(one, { unchecked: true, moved: [] } as never)]).toEqual([false, true, true, true]);
});
