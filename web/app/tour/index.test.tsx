import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { NewPageWindow } from "../new-page.tsx";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { Tour } from "./index.tsx";

const NAMES = ["Welcome to Factkeep", "Write anything", "Every page keeps its story", "Helpers ask first", "Make it yours"];

const renderTour = ({ role = "manage", startAt = 0 }: { role?: "manage" | "read"; startAt?: number }): string => {
  const space = { me: { name: "people/ana", role, title: "My space" }, answers: { read: () => ({ state: "asking" }), watch: () => () => undefined } } as unknown as Space;
  const going = { place: { before: "", path: "/tour", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <NewPageWindow>
            <Tour startAt={startAt} />
          </NewPageWindow>
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

/// Scenario: tour: The tour starts at Welcome to Factkeep
test("the tour starts at Welcome to Factkeep", () => {
  const html = renderTour({});
  expect(html).toContain("data-tour");
  expect(html).toContain("Step 1 of 5");
  expect(html).toContain("about 3 minutes");
  expect(html).toContain("Welcome to Factkeep");
  expect(html).toContain("Skip tour");
  expect(html).toContain('href="/home"');
  expect(html).toMatch(/<button[^>]*disabled[^>]*>Back<\/button>/);
  expect(html).toContain(">Next<");
});

/// Scenario: tour: The tour has five steps in order
test("the tour has five steps in order", () => {
  NAMES.forEach((name, at) => {
    const html = renderTour({ startAt: at });
    expect(html).toContain(`Step ${at + 1} of 5`);
    expect(html).toContain(`>${name}</h2>`);
  });
});

/// Scenario: tour: The tour ends at Home or a first page
test("the tour ends at Home or a first page", () => {
  const html = renderTour({ startAt: NAMES.length - 1 });
  expect(html).toContain("Step 5 of 5");
  expect(html).toContain("Make it yours");
  expect(html).toContain("Back to Home");
  expect(html).toContain('href="/home"');
  expect(html).toContain("Write your first page");
  expect(html).not.toContain(">Next<");
});

/// Scenario: tour: The tour asks for no setup
test("the tour asks for no setup", () => {
  NAMES.forEach((_, at) => {
    const html = renderTour({ startAt: at });
    expect(html).not.toContain("Sign in");
    expect(html).not.toContain("Keep your key");
    expect(html).not.toContain("Your key");
    expect(html).not.toContain("Add an assistant");
    expect(html).not.toContain("account");
    expect(html).not.toContain("/marketplace");
    expect(html).not.toContain("<form");
    expect(html).not.toContain('type="password"');
    expect(html).not.toContain('type="file"');
  });
});

/// Scenario: tour: Someone who may only read can take the tour
test("someone who may only read can take the tour", () => {
  const html = renderTour({ role: "read", startAt: NAMES.length - 1 });
  expect(html).toContain("Step 5 of 5");
  expect(html).toContain("Back to Home");
  expect(html).toContain('href="/home"');
  expect(html).not.toContain("Write your first page");
});
