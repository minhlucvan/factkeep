//! A page made from a canvas: the plan view, its pinned source, stale state, approval and the Create tasks action.
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { CanvasFromPanel, PagesPanel, type CanvasHandoff } from "./handoff.tsx";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";

const inSpace = (what: ReactNode, values: Record<string, unknown>, role = "work"): string => {
    const space = { me: { name: "people/ana", role }, answers: { read: (question: string) => ({ answer: { value: values[question] }, why: undefined, state: "fresh" }), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
    const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
    return renderToStaticMarkup(
        <SpaceContext value={space}>
            <GoingContext value={going}>
                <TellingContext value={{} as Telling}>{what}</TellingContext>
            </GoingContext>
        </SpaceContext>,
    );
};

const review = (handoff: CanvasHandoff, kind = "fact"): Reviewed => ({ key: "plans/launch", version: 1, latest: 1, kind, title: "Launch plan", handoff } as unknown as Reviewed);

const handoff = (more: Partial<CanvasHandoff> = {}): CanvasHandoff => ({
    page: { key: "plans/launch", version: 1 },
    canvas: { key: "canvases/launch", version: 7 },
    elements: ["s1", "s2"],
    view: "plan",
    stale: false,
    canvas_newest: 7,
    approved: null,
    tasks: [],
    ...more,
});

const agents = { "/v1/team/agents {}": { agents: [] } };

/// Scenario: canvas-handoff: The plan page shows the plan
/// Scenario: canvas-handoff: The page pins the canvas
/// Scenario: canvas-handoff: The page says where it came from
/// Scenario: canvas-handoff: No plan overlay
/// Scenario: canvas-handoff: Tasks wait for approval
test("a plan page shows where it came from and waits for approval before tasks", () => {
    const html = inSpace(<CanvasFromPanel review={review(handoff())} />, agents, "approve");
    expect(html).toContain('aria-label="Plan"');
    expect(html).toContain("From the canvas");
    expect(html).toContain("canvases/launch");
    expect(html).toContain("at version 7");
    expect(html).toContain("Elements used: s1, s2");
    expect(html).toContain("Approve page");
    expect(html).toContain("A person must approve this page before tasks can be created from it.");
    expect(html).not.toContain(">Create tasks<");
});

/// Scenario: canvas-handoff: Another output
/// Scenario: canvas-handoff: Another page is not a plan
test("a summary page is an ordinary page, not a plan", () => {
    const html = inSpace(<CanvasFromPanel review={review(handoff({ view: "summary" }))} />, agents, "approve");
    expect(html).not.toContain('aria-label="Plan"');
    expect(html).toContain('aria-label="From the canvas"');
    expect(html).toContain("at version 7");
});

/// Scenario: canvas-handoff: The canvas changes
/// Scenario: canvas-handoff: The page is updated
/// Scenario: canvas-handoff: The page is stale and tasks exist
test("a page whose canvas moved is stale and offers to update", () => {
    const html = inSpace(<CanvasFromPanel review={review(handoff({ stale: true, canvas_newest: 8, tasks: [{ key: "sys/tasks/1", title: "Draw the plan", stage: "ready" }] }))} />, agents, "work");
    expect(html).toContain("The canvas moved on to version 8");
    expect(html).toContain("Update to version 8");
    expect(html).toContain("Draw the plan");
});

/// Scenario: canvas-handoff: A person approves the page
/// Scenario: canvas-handoff: Tasks are ordinary and pinned
/// Scenario: canvas-handoff: A task moves
/// Scenario: canvas-handoff: A task is done
/// Scenario: canvas-handoff: A task waits for a person
test("an approved plan page shows its tasks and their state, and can create tasks", () => {
    const html = inSpace(<CanvasFromPanel review={review(handoff({ approved: { version: 1, by: "people/ana", at: "2027-01-01T00:00:00Z" }, tasks: [{ key: "sys/tasks/1", title: "Draw the plan", stage: "done" }, { key: "sys/tasks/2", title: "Ask a person", stage: "waiting", held_by: "agents/writer" }] }))} />, agents, "work");
    expect(html).toContain("Approved by Ana.");
    expect(html).toContain("Draw the plan");
    expect(html).toContain("done");
    expect(html).toContain("Ask a person");
    expect(html).toContain("waiting");
    expect(html).toContain("Create tasks");
    expect(html).toContain("Add another task");
    expect(html).toContain('href="/t/1"');
});

/// Scenario: canvas-handoff: A reader opens the page
/// Scenario: canvas-handoff: A reader creates tasks
test("a reader sees the page and gets no approve, update or create action", () => {
    const html = inSpace(<CanvasFromPanel review={review(handoff({ stale: true, canvas_newest: 8 }))} />, agents, "read");
    expect(html).toContain("The canvas moved on to version 8");
    expect(html).not.toContain(">Approve page<");
    expect(html).not.toContain("Update to version 8");
    expect(html).not.toContain(">Create tasks<");
});

/// Scenario: canvas-handoff: New page from the canvas
/// Scenario: canvas-handoff: The canvas and the page link
/// Scenario: canvas-handoff: No page is made
test("a canvas lists its pages and makes a page only when asked", () => {
    const values = { "/v1/canvas?key=canvases%2Flaunch": { key: "canvases/launch", version: 7, title: "Launch", pages: [{ key: "plans/launch", version: 1, title: "Launch plan", canvas_version: 7, elements: ["s1"], view: "plan", stale: false, approved: null }], tasks: [] } };
    const html = inSpace(<PagesPanel canvas="canvases/launch" version={7} selectedIds={["s1"]} speaks canvasTitle="Launch" />, values);
    expect(html).toContain("Pages from this canvas");
    expect(html).toContain("Launch plan");
    expect(html).toContain("New page");
    expect(html).toContain("1 selected element is pinned.");
    expect(html).toContain("never changes the canvas");
    expect(html).toContain("Summary");
    expect(html).toContain("Decision");
    expect(html).toContain("Brief");
    expect(html).toContain("Free page");
    const reader = inSpace(<PagesPanel canvas="canvases/launch" version={7} selectedIds={[]} speaks={false} canvasTitle="Launch" />, values, "read");
    expect(reader).not.toContain("New page");
    expect(reader).toContain("Launch plan");
});
