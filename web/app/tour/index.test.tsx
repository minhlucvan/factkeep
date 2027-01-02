import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { keys } from "../keys.ts";
import { NewPageWindow } from "../new-page.tsx";
import { GoingContext, OpeningContext, SpaceContext, TellingContext, type Going, type Opening, type Telling } from "../using.tsx";
import { STEPS, Tour, tourActions } from "./index.tsx";

const NAMES = ["Write a page", "Find anything", "Look back", "Bring in notes", "Ask a helper", "Make it yours"];
const PICTURES = [
  "tour-1-write-a-page.webp",
  "tour-2-find-anything.webp",
  "tour-3-look-back.webp",
  "tour-4-bring-in-notes.webp",
  "tour-5-ask-a-helper.webp",
  "tour-6-make-it-yours.webp",
];

type Role = "manage" | "work" | "read";

/** Draws the tour in the real contexts. The space throws if the tour asks it anything or acts on it. */
const renderTour = ({ role = "manage", startAt = 0, before = "" }: { role?: Role; startAt?: number; before?: string } = {}): string => {
  const space = {
    me: { name: "people/ana", role, title: "My space", workspace: "tea" },
    answers: {
      read: () => {
        throw new Error("the tour must not ask the space for data");
      },
      watch: () => () => undefined,
    },
    act: async () => {
      throw new Error("the tour must not act on the space");
    },
  } as unknown as Space;
  const going = {
    place: { before, path: "/tour", query: new URLSearchParams() },
    link: (to: string) => ({ href: `${before}${to}`, onOpen: () => undefined }),
    go: () => undefined,
    settle: () => undefined,
  } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  const opening: Opening = {
    newPage: () => {
      throw new Error("the tour must not write a page on view");
    },
    copy: () => undefined,
    settings: () => {
      throw new Error("the tour must not open settings on view");
    },
    invite: () => undefined,
  };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <OpeningContext value={opening}>
            <NewPageWindow>
              <Tour startAt={startAt} />
            </NewPageWindow>
          </OpeningContext>
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

const sentences = (text: string): number => text.replaceAll("**", "").split(/[.!?](?:\s|$)/).filter((one) => one.trim().length > 0).length;

/// Scenario: tour: The tour starts at Write a page
test("the tour starts at Write a page", () => {
  const html = renderTour();
  expect(html).toContain("data-tour");
  expect(html).toContain("Step 1 of 6");
  expect(html).toContain("about 3 minutes");
  expect(html).toContain(">Write a page</h2>");
  expect(html).toContain("Skip tour");
  expect(html).toContain('href="/home"');
  expect(html).toMatch(/<button[^>]*disabled[^>]*>Back<\/button>/);
  expect(html).toContain(">Next<");
  expect(html).toContain('src="/built/tour-1-write-a-page.webp"');
  expect(html).not.toContain("Welcome to Factkeep");
});

/// Scenario: tour: The tour has six steps in order
test("the tour has six steps in order", () => {
  expect(STEPS.map(({ name }) => name)).toEqual(NAMES);
  NAMES.forEach((name, at) => {
    const html = renderTour({ startAt: at });
    expect(html).toContain(`Step ${at + 1} of 6`);
    expect(html).toContain(`>${name}</h2>`);
    expect(html).toContain(`src="/built/${PICTURES[at]!}"`);
  });
  for (const old of ["Welcome to Factkeep", "Write anything", "Every page keeps its story", "Helpers ask first"]) expect(renderTour()).not.toContain(old);
});

/// Scenario: tour: Every step has a picture, a text and a Try it action
test("every step has a picture, a text and a Try it action", () => {
  expect(STEPS.map(({ picture }) => picture.file)).toEqual(PICTURES);
  STEPS.forEach((step, at) => {
    const html = renderTour({ startAt: at });
    expect(html).toContain(`src="/built/${step.picture.file}"`);
    expect(html).toContain(`alt="${step.picture.alt}"`);
    expect(step.picture.alt.trim().length).toBeGreaterThan(20);
    expect(sentences(step.text)).toBeGreaterThanOrEqual(2);
    expect(sentences(step.text)).toBeLessThanOrEqual(4);
    expect(html).toContain(">Try it<");
    expect(html).toContain("data-tour-try=");
    expect(html).not.toContain("Example");
    expect(html).not.toContain("EXAMPLE");
  });
});

/// Scenario: tour: The tour's pictures are real captures kept beside it
test("the tour's pictures are real captures kept beside it", () => {
  expect(STEPS.map(({ picture }) => picture.file)).toEqual(PICTURES);
  expect(new Set(STEPS.map(({ picture }) => picture.alt)).size).toBe(6);
  STEPS.forEach((_, at) => {
    const html = renderTour({ startAt: at });
    const img = /<img[^>]*>/.exec(html)?.[0] ?? "";
    expect(img).toContain(`src="/built/${PICTURES[at]!}"`);
    expect(img).toContain('width="1200"');
    expect(img).toContain('height="750"');
    expect(html).not.toContain("data:image");
  });
});

/// Scenario: tour: Each Try it opens the real action
test("each Try it opens the real action", () => {
  // The same calls as Home's Write a page, the Search command, the Hand work command and Settings -> Space.
  const calls: { write: unknown[][]; find: number; settings: unknown[][] } = { write: [], find: 0, settings: [] };
  const run = vi.spyOn(keys, "run");
  try {
    const acts = tourActions({
      newPage: (below, how) => void calls.write.push([below, how]),
      find: () => void (calls.find += 1),
      settings: (at) => void calls.settings.push([at]),
    });
    acts.writePage?.();
    expect(calls.write).toEqual([["", { isAtOnce: true }]]);
    acts.find();
    expect(calls.find).toBe(1);
    acts.hand();
    expect(run).toHaveBeenCalledWith("hand", "click");
    acts.settings();
    expect(calls.settings).toEqual([["space"]]);
  } finally {
    run.mockRestore();
  }
  // Every step names its real target.
  expect(renderTour({ startAt: 0 })).toContain('data-tour-try="write"');
  expect(renderTour({ startAt: 1 })).toContain('data-tour-try="find"');
  expect(renderTour({ startAt: 2 })).toContain('href="/pages/start-here?panel=history"');
  expect(renderTour({ startAt: 3 })).toContain('href="/bring-in"');
  const helper = renderTour({ startAt: 4 });
  expect(helper).toContain('data-tour-try="hand"');
  expect(helper).toContain('data-command="hand"');
  expect(helper).toContain('href="/today"');
  const yours = renderTour({ startAt: 5 });
  expect(yours).toContain('href="/home?create-space"');
  expect(yours).toContain('data-tour-try="create"');
  expect(yours).toContain('data-tour-try="settings"');
  // Links keep the space prefix in front of the address.
  expect(renderTour({ startAt: 2, before: "/s/tea" })).toContain('href="/s/tea/pages/start-here?panel=history"');
  // A writer who does not manage sees Settings, not Create a space.
  const work = renderTour({ startAt: 5, role: "work" });
  expect(work).toContain('data-tour-try="settings"');
  expect(work).not.toContain('data-tour-try="create"');
});

/// Scenario: tour: The tour ends at Home or a first page
test("the tour ends at Home or a first page", () => {
  const html = renderTour({ startAt: NAMES.length - 1 });
  expect(html).toContain("Step 6 of 6");
  expect(html).toContain(">Make it yours</h2>");
  expect(html).toContain("Back to Home");
  expect(html).toContain('href="/home"');
  expect(html).toContain("Write your first page");
  expect(html).not.toContain(">Next<");
});

/// Scenario: tour: The tour asks for no setup
test("the tour asks for no setup", () => {
  NAMES.forEach((_, at) => {
    const html = renderTour({ startAt: at });
    for (const gone of ["Sign in", "Keep your key", "Your key", "Add an assistant", "assistant", "account", "/marketplace", "api key", "<form", 'type="password"', 'type="file"']) {
      expect(html, `step ${at + 1}: ${gone}`).not.toContain(gone);
    }
  });
});

/// Scenario: tour: The tour adds no page and sends no request
test("the tour adds no page and sends no request", () => {
  const run = vi.spyOn(keys, "run");
  try {
    for (let at = 0; at < NAMES.length; at++) {
      // The space in renderTour throws on a read or an act; a page drawn proves neither happened.
      expect(() => renderTour({ startAt: at })).not.toThrow();
    }
    expect(run).not.toHaveBeenCalled();
    const html = renderTour();
    expect(html).not.toContain('role="dialog"');
    expect(html).not.toContain("<form");
  } finally {
    run.mockRestore();
  }
});

/// Scenario: tour: Someone who may only read can take the tour
test("someone who may only read can take the tour and sees no write action", () => {
  const read = (at: number): string => renderTour({ role: "read", startAt: at });
  for (let at = 0; at < NAMES.length; at++) {
    const html = read(at);
    expect(html).toContain(`Step ${at + 1} of 6`);
    expect(html).toContain(`>${NAMES[at]}</h2>`);
    for (const write of ['data-tour-try="write"', 'data-tour-try="bring"', 'data-tour-try="hand"', 'data-tour-try="create"', "Write your first page"]) {
      expect(html, `step ${at + 1}: ${write}`).not.toContain(write);
    }
  }
  expect(read(0)).not.toContain("data-tour-try=");
  expect(read(3)).not.toContain("data-tour-try=");
  expect(read(1)).toContain('data-tour-try="find"');
  expect(read(2)).toContain('data-tour-try="history"');
  expect(read(4)).toContain('data-tour-try="today"');
  expect(read(5)).toContain('data-tour-try="settings"');
  expect(read(5)).toContain("Back to Home");
  expect(read(5)).toContain('href="/home"');
});
