import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Members, Today } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { AGENTS, BEGINNING, FAVOURITES, HAND_INS, MEMBERS, placesIn, SPACES, TODAY, TRASH } from "../questions.ts";
import { GoingContext, OpeningContext, SpaceContext, TellingContext, type Going, type Opening, type Telling } from "../using.tsx";
import { SideList } from "./side.tsx";

/** The built-in admin, which every space has. */
const admin = { agent: "agents/admin", approved: 1, stands: "in", quiet: true, seat: { place: "writes", window: false, tools: {} } };

const nothing: Today = {
  yes: { list: [], total: 0, complete: true },
  mine: { list: [], total: 0, complete: true },
  stopped: { list: [], total: 0, complete: true },
  questions: { list: [], total: 0, complete: true },
  mentions: [],
  mentions_total: 0,
  briefs: [],
  upto: 1,
  complete: true,
};

/** What the side list asks about a space with these members. */
const answers = (members: Members["members"]): Record<string, unknown> => ({
  [MEMBERS]: { members },
  [AGENTS]: { agents: [admin] },
  [BEGINNING]: { is_new: true, folders: [] },
  [placesIn("")]: { places: [{ key: "handbook", page: null, below: 3, written: null }], total: 1 },
  [FAVOURITES]: { favourites: [] },
  [SPACES]: { spaces: [] },
  [TODAY]: nothing,
  [HAND_INS]: { hand_ins: [] },
  [TRASH]: { pages: [], total: 0, upto: 1, complete: true },
});

/** Draws the side list for somebody to whom the server answers this, as web/app/views/all.test.tsx draws a part. */
function drawn(answers: Record<string, unknown>, role = "manage"): string {
  const read = (question: string) => ({ ...(question in answers && { answer: { at: 1, value: answers[question] } }) });
  const space = { me: { name: "people/ana", role, title: "My space" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { place: { before: "", path: "/home", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  const opening: Opening = { newPage: () => undefined, copy: () => undefined, settings: () => undefined, invite: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <OpeningContext value={opening}>
            <SideList onFind={() => undefined} adds={null} />
          </OpeningContext>
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
}

/// Scenario: company-starters: A personal space keeps Company at the side
test("a personal space keeps Company at the side", () => {
  const html = drawn(answers([{ name: "people/ana", role: "manage" }]));
  for (const says of ["Company", "Handbook", "Policies", "Mandates"]) expect(html).toContain(says);
  expect(html).toContain('href="/pages/handbook"');
  expect(html).toContain('href="/trust"');
  expect(html).toContain('href="/trust?mandates"');
  for (const away of ["Members", "Tasks", "Journal"]) expect(html).not.toContain(away);
  for (const href of ['href="/people"', 'href="/tasks"', 'href="/journal"']) expect(html).not.toContain(href);
});

/// Scenario: company-starters: A team space keeps its Company as before
test("a team space keeps its Company as before", () => {
  const html = drawn(answers([{ name: "people/ana", role: "manage" }, { name: "people/bo", role: "work" }]));
  for (const says of ["Company", "Handbook", "Policies", "Mandates", "Team", "Members", "Tasks", "Journal"]) expect(html).toContain(says);
  for (const href of ['href="/people"', 'href="/tasks"', 'href="/journal"']) expect(html).toContain(href);
  expect(html.indexOf(">Company<")).toBeLessThan(html.indexOf(">Team<"));
});
