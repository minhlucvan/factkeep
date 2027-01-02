//! The canvas can be used and read without chat, and its controls and reading path have names.
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { canvasPageAddress, mayEditCanvas, saveCanvas, saveNotice, saveRequest, watchLeaving } from "./engine.ts";
import { CanvasRead, NewCanvasButton } from "./index.ts";
import { ActivityPanel, GiveWorkPanel, ProposalsPanel, ThreadsPanel } from "./panels.tsx";
import { PresentView } from "./present.tsx";
import { emptyCanvas, addFrame, addShape, addSticky, setText } from "./model.ts";
import { Surface, describe } from "./surface.tsx";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import css from "./canvas.css?raw";
import editorSource from "./editor.tsx?raw";
import engineSource from "./engine.ts?raw";
import modelSource from "./model.ts?raw";
import panelsSource from "./panels.tsx?raw";
import presentSource from "./present.tsx?raw";
import surfaceSource from "./surface.tsx?raw";

const answers = (values: Record<string, unknown>) => ({
  read: (question: string) => ({ answer: { value: values[question] }, why: undefined, state: "fresh" }),
  watch: () => () => undefined,
});

const inSpace = (what: ReactNode, values: Record<string, unknown>, role = "work"): string => {
  const space = { me: { name: "people/ana", role }, answers: answers(values), words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

const canvas = () => {
    let one = emptyCanvas();
    one = addFrame(one, 0, 0, "Launch").canvas;
    one = addSticky(one, 10, 20, "f1").canvas;
    one = addShape(one, 300, 100).canvas;
    return one;
};

/// Scenario: web-canvas: Presenting a frame
/// Scenario: web-canvas: No public link
/// Scenario: web-canvas: A reader presents
test("a reader can present a frame, and there is no public link", () => {
    const html = renderToStaticMarkup(<PresentView canvas={canvas()} frameId="f1" onClose={() => undefined} />);
    expect(html).toContain("Presenting Launch");
    expect(html).toContain("Only people who can open this canvas see it.");
    expect(html).toContain("Close");
    expect(html).not.toContain("Share");
    expect(html).not.toContain("http");
});

/// Scenario: canvas-threads: An agent is named
/// Scenario: canvas-agent: A person wants an agent to answer
test("comments and threads have names, and there is no chat or message list", () => {
    const one = { thread: "sys/reviews/canvases/launch/c1", about: 1, at: { element: "s1" }, said: [{ key: "sys/reviews/canvases/launch/c1", version: 1, by: "people/ana", at: "2027-01-01T00:00:00Z", text: "Is this right?" }], asked: [], may_resolve: true };
    const values = { "/v1/page/threads?page=canvases%2Flaunch": { threads: [one], open: 1, resolved: 0, newest: 1 }, "/v1/page/threads?page=canvases%2Flaunch&resolved=true": { threads: [], open: 1, resolved: 0, newest: 1 } };
    const html = inSpace(<ThreadsPanel page="canvases/launch" version={1} speaks selected="s1" onPick={() => undefined} />, values);
    expect(html).toContain("Comments and threads");
    expect(html).toContain("On element s1");
    expect(html).toContain("Is this right?");
    expect(html).toContain("Reply to the thread");
    expect(html).toContain("Comment on element s1");
    expect(html).toContain("naming an agent asks it a question");
    expect(html).not.toMatch(/chat now|message list|Send a message|chat inbox|composer/i);
});

/// Scenario: canvas-agent: The Activity drawer is opened
/// Scenario: canvas-agent: A person opens the canvas
/// Scenario: canvas-agent: A harness agent works
/// Scenario: canvas-agent: An external agent comments
test("the Activity drawer shows live work and Stop only for a harness agent, not messages", () => {
    const activity = {
        canvas: "canvases/launch", version: 1, title: "Launch", proposals: [],
        tasks: [{ key: "sys/tasks/1", title: "Draw the plan", stage: "ready" }],
        agents: [
            { agent: "agents/builder", harness: true, work: { runs: true, steps: [{ id: "1", what: "reading the canvas", is: "runs" }] } },
            { agent: "agents/writer", harness: false },
        ],
        entries: [{ kind: "comment", key: "sys/reviews/canvases/launch/c1", version: 1, at: "2027-01-01T00:00:00Z", by: "agents/writer", text: "Who is it for?", element: "s1" }],
        more: false,
    };
    const html = inSpace(<ActivityPanel page="canvases/launch" />, { "/v1/canvas/activity?canvas=canvases%2Flaunch": activity });
    expect(html).toContain("Activity");
    expect(html).toContain("At work");
    expect(html).toContain("reading the canvas");
    expect(html).toContain("Stop");
    expect(html).toContain("Factkeep does not run it.");
    expect(html).toContain("Draw the plan");
    expect(html).toContain("Who is it for?");
    expect(html).not.toContain("<textarea");
    expect(html).not.toContain("Send a message");
    expect(html).not.toContain("<h3>Messages</h3>");
});

/// Scenario: canvas-agent: A reader tries to stop an agent
/// Scenario: canvas-proposals: A reader tries to accept
test("a person who may only read sees no Accept, Reject or Stop", () => {
    const proposals = { canvas: "canvases/launch", proposals: [{ key: "sys/canvas-proposals/f1/agents/writer/1", version: 1, proposal: { canvas: "canvases/launch", base: 1, operations: [{ op: "add", element: { id: "s2" } }], author: "agents/writer", status: "pending" } }] };
    const proposalsHtml = inSpace(<ProposalsPanel page="canvases/launch" version={1} />, { "/v1/canvas/proposals?canvas=canvases%2Flaunch": proposals }, "read");
    expect(proposalsHtml).toContain("Proposal by");
    expect(proposalsHtml).not.toContain(">Accept<");
    expect(proposalsHtml).not.toContain(">Reject<");
    const activity = { canvas: "canvases/launch", version: 1, title: "Launch", proposals: [], tasks: [], agents: [{ agent: "agents/builder", harness: true, work: { runs: true, steps: [] } }], entries: [], more: false };
    const activityHtml = inSpace(<ActivityPanel page="canvases/launch" />, { "/v1/canvas/activity?canvas=canvases%2Flaunch": activity }, "read");
    expect(activityHtml).not.toContain(">Stop<");
});

/// Scenario: canvas-agent: Give work from a selection
/// Scenario: canvas-agent: The agent reads beyond the selection
test("Give work names its inputs and says a selection is not a wall", () => {
    const html = inSpace(<GiveWorkPanel page="canvases/launch" version={2} selectedIds={["s1"]} />, { "/v1/team/agents {}": { agents: [] } });
    expect(html).toContain("Give work");
    expect(html).toContain("1 selected element is handed over");
    expect(html).toContain("not a wall");
    expect(html).toContain("Give work");
});

/// Scenario: web-canvas: Keyboard only
/// Scenario: web-canvas: The text outline
/// Scenario: web-canvas: A narrow window
/// Scenario: web-canvas: Reduced motion
test("the canvas has a keyboard outline and reduced motion is respected", () => {
    expect(css).toContain("prefers-reduced-motion: reduce");
    expect(css).toContain("@media (max-width: 420px)");
    expect(css).toContain(".canvas-outline button");
    expect(css).toContain(".canvas-pin");
});

/// The design puts the tools inside the board, over the drawing, with the pointer active. Each tool has a name, so an
/// icon alone still says what it does to a screen reader and on hover.
test("the canvas tools float inside the board and every icon has a name", () => {
    expect(css).toContain(".canvas-board-wrap");
    expect(css).toContain(".canvas-board-tools");
    expect(css).toContain(".canvas-tool.is-on");
    expect(editorSource).not.toContain("canvas-toolbar");
    const wrap = editorSource.slice(editorSource.indexOf("canvas-board-wrap"));
    expect(wrap).toContain("<Surface");
    expect(wrap.indexOf("<Surface")).toBeLessThan(wrap.indexOf("canvas-board-tools"));
    expect(editorSource).toContain("aria-label={name}");
    expect(editorSource).toContain("title={name}");
});

/// The owner asked that a canvas be designed as a page, not as a separate app: the page heading is its title, the page
/// keeps its comments, and the canvas-specific proposal, plan-page, task and give-work panels are not part of it.
test("a canvas is one page: no title of its own and no proposal, pages or give-work panels", () => {
    expect(editorSource).not.toContain("Canvas title");
    expect(editorSource).not.toContain("canvas-title");
    expect(editorSource).not.toContain("canvas-tabs");
    expect(editorSource).not.toContain("ProposalsPanel");
    expect(editorSource).not.toContain("PagesPanel");
    expect(editorSource).not.toContain("GiveWorkPanel");
    expect(editorSource).not.toContain("ActivityPanel");
    expect(editorSource).toContain("canvas-comments");
    expect(editorSource).toContain("ThreadsPanel");
    expect(css).toContain(".canvas-comments");
    expect(css).not.toContain(".canvas-tabs");
    expect(css).not.toContain(".canvas-title");
    expect(css).not.toContain(".canvas-activity");
});

/// Scenario: web-canvas: A sketch is saved
test("a sketch is saved as one version of the canvas that was read", () => {
    let one = emptyCanvas();
    one = addSticky(one, 10, 20).canvas;
    one = setText(one, "s1", "Who is it for?");
    one = addShape(one, 300, 100).canvas;
    const request = saveRequest({ key: "canvases/launch", version: 3 }, { title: "Old" }, " Launch sketch ", one);
    expect(request.artifacts[0]!.key).toBe("canvases/launch");
    expect(request.artifacts[0]!.saw).toBe(3);
    expect(request.artifacts[0]!.artifact._artifact.title).toBe("Launch sketch");
    expect(request.artifacts[0]!.artifact._artifact.body.canvas.elements).toHaveLength(2);
    const first = request.artifacts[0]!.artifact._artifact.body.canvas.elements[0]!;
    expect("sticky" in first.kind && first.kind.sticky.text).toBe("Who is it for?");
});

/// Scenario: web-canvas: A reader opens the canvas
/// Scenario: web-canvas: A card opens its page
test("a reader opens the canvas read-only, and a card points at its page", () => {
    expect(mayEditCanvas("read", 1, 1)).toBe(false);
    expect(mayEditCanvas("work", 1, 2)).toBe(false);
    expect(mayEditCanvas("work", 2, 2)).toBe(true);
    expect(canvasPageAddress("pages/brief")).toBe("/w/pages/brief");
    expect(describe(emptyCanvas().elements[0] ?? addSticky(emptyCanvas(), 0, 0).canvas.elements[0]!)).toContain("sticky");
});

/// Scenario: web-canvas: Stored text gives orders
/// Scenario: canvas: Words in a sticky are data
test("stored words on a canvas are drawn as text and never as markup", () => {
    let one = emptyCanvas();
    one = addSticky(one, 10, 20).canvas;
    one = setText(one, "s1", "<script>alert(1)</script> <b>not bold</b>");
    const html = renderToStaticMarkup(<Surface canvas={one} camera={{ x: 0, y: 0, zoom: 1 }} selectedIds={[]} isConnecting={false} readOnly onPick={() => undefined} onMove={() => undefined} onPan={() => undefined} onKey={() => undefined} />);
    expect(html).toContain("&lt;script&gt;alert(1)");
    expect(html).toContain("&lt;/script");
    expect(html).not.toContain("<script>alert(1)</script>");
    expect(html).toContain("&lt;b&gt;not bold&lt;/b&gt;");
});

/// Scenario: canvas: The save does not reach the store
test("a save that fails is not called saved, and the person is told", async () => {
    let one = emptyCanvas();
    one = addSticky(one, 10, 20).canvas;
    const result = await saveCanvas(
        async () => {
            throw new Error("the connection stopped");
        },
        { key: "canvases/launch", version: 3 },
        { title: "Old" },
        "Launch",
        one,
        [],
        () => false,
        () => "the connection stopped",
    );
    expect(result.ok).toBe(false);
    if (!result.ok) {
        expect(result.notice.tone).toBe("error");
        expect(result.notice.words).toContain("not saved");
        expect(result.notice.words).toContain("the connection stopped");
    }
    // A collision says that nothing from this tab was saved, and names what to load instead.
    const moved = saveNotice(true, "");
    expect(moved.tone).toBe("conflict");
    expect(moved.words).toContain("Nothing from this tab was saved");

    let sent: { path?: string } = {};
    const saved = await saveCanvas(
        async (path) => {
            sent = { path };
        },
        { key: "canvases/launch", version: 3 },
        { title: "Old" },
        "Launch",
        one,
        [],
        () => false,
        () => "",
    );
    expect(saved.ok).toBe(true);
    expect(sent.path).toBe("/v1/team/push");
});

/// Scenario: canvas: Leaving the canvas
test("leaving the canvas tries a checkpoint only when something is not saved", () => {
    const win = new EventTarget();
    const doc = Object.assign(new EventTarget(), { visibilityState: "visible" });
    let saves = 0;
    let dirty = true;
    const stop = watchLeaving(
        () => dirty,
        () => {
            saves += 1;
        },
        win as unknown as Parameters<typeof watchLeaving>[2],
        doc as unknown as Parameters<typeof watchLeaving>[3],
    );
    win.dispatchEvent(new Event("pagehide"));
    expect(saves).toBe(1);
    doc.visibilityState = "hidden";
    doc.dispatchEvent(new Event("visibilitychange"));
    expect(saves).toBe(2);
    doc.visibilityState = "visible";
    doc.dispatchEvent(new Event("visibilitychange"));
    expect(saves).toBe(2);
    dirty = false;
    win.dispatchEvent(new Event("pagehide"));
    expect(saves).toBe(2);
    dirty = true;
    stop();
    expect(saves).toBe(3);
    win.dispatchEvent(new Event("pagehide"));
    expect(saves).toBe(3);
});

/// Scenario: web-canvas: The app serves a canvas
test("the app front serves the canvas and the new canvas button", () => {
    expect(typeof CanvasRead).toBe("function");
    expect(typeof NewCanvasButton).toBe("function");
});

/// Scenario: web-canvas: A plugin is installed
test("the canvas runs no stored or plugin code", () => {
    for (const source of [editorSource, engineSource, modelSource, panelsSource, presentSource, surfaceSource]) {
        expect(source).not.toMatch(/dangerouslySetInnerH[T]ML|innerH[T]ML|ev[a]l\(|new Function|import\(/);
    }
});
