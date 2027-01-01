//! What a canvas of 2,000 elements costs: open it, draw its outline, move and group a selection, fit it and pan and zoom.
//! The numbers are recorded in docs/limits.md. The ceiling here is a generous guard, not a tight measurement: a slow
//! machine must still pass, and a change that makes a common action take seconds must fail.

import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import {
    fitView, framesOf, groupInFrame, moveMany, previewOf, presentationOf, problem, type Canvas, type CanvasElement,
} from "./model.ts";
import { Surface } from "./surface.tsx";

const at = (x: number, y: number, width: number, height: number) => ({ x, y, width, height });

/** 2,000 elements of every kind: 20 frames, 1,300 stickies, 300 texts, 200 shapes, 100 cards, 60 inks and 20 connectors. */
const largeCanvas = (): Canvas => {
    const elements: CanvasElement[] = [];
    const frames: string[] = [];
    for (let number = 0; number < 20; number += 1) {
        const id = `f${number + 1}`;
        frames.push(id);
        elements.push({ id, at: at((number % 5) * 1100, Math.floor(number / 5) * 800, 1000, 640), kind: { frame: { title: `Frame ${number + 1}` } } });
    }
    // The first 400 stickies sit in frames, so a presentation and a move of a frame exercise children too.
    const put = (element: CanvasElement, frame?: string): void => {
        elements.push(frame === undefined ? element : { ...element, frame });
    };
    for (let number = 0; number < 1300; number += 1) {
        put({ id: `s${number + 1}`, at: at((number % 100) * 260, Math.floor(number / 100) * 160, 220, 120), kind: { sticky: { text: `Sticky ${number + 1}` } } }, number < 400 ? frames[number % frames.length] : undefined);
    }
    for (let number = 0; number < 300; number += 1) {
        put({ id: `t${number + 1}`, at: at((number % 60) * 320, 2200 + Math.floor(number / 60) * 120, 300, 72), kind: { text: { text: `Text ${number + 1}` } } });
    }
    const shapes = ["rectangle", "ellipse", "diamond"] as const;
    for (let number = 0; number < 200; number += 1) {
        put({ id: `h${number + 1}`, at: at((number % 40) * 300, 3000 + Math.floor(number / 40) * 160, 180, 100), kind: { shape: { shape: shapes[number % shapes.length]!, text: `Shape ${number + 1}` } } });
    }
    for (let number = 0; number < 100; number += 1) {
        put({ id: `k${number + 1}`, at: at((number % 25) * 300, 4000 + Math.floor(number / 25) * 150, 240, 120), kind: { card: { key: `notes/${number + 1}`, version: 1 } } });
    }
    for (let number = 0; number < 60; number += 1) {
        const points = Array.from({ length: 20 }, (_, point) => ({ x: number * 40 + point * 3, y: 5000 + point * 2 }));
        put({ id: `i${number + 1}`, at: at(number * 40, 5000, 60, 40), kind: { ink: { points } } });
    }
    for (let number = 0; number < 20; number += 1) {
        put({ id: `c${number + 1}`, at: at(number % 10, number * 10, 10, 10), kind: { connector: { from: `s${number + 1}`, to: `s${number + 2}` } } });
    }
    return { format: 1, elements };
};

const median = (work: () => void, rounds = 5): number => {
    // One warm pass, then the middle of `rounds` timings, so a first-call start-up cost is not the answer.
    work();
    const times: number[] = [];
    for (let round = 0; round < rounds; round += 1) {
        const start = performance.now();
        work();
        times.push(performance.now() - start);
    }
    times.sort((one, other) => one - other);
    return times[Math.floor(times.length / 2)]!;
};

const round = (milliseconds: number): number => Math.round(milliseconds * 100) / 100;

/// Scenario: web-canvas: A large canvas
test("a canvas of 2,000 elements opens, moves, groups and fits within a usable time", () => {
    const canvas = largeCanvas();
    expect(canvas.elements).toHaveLength(2_000);
    expect(problem(canvas)).toBeUndefined();

    const problemMs = median(() => {
        expect(problem(canvas)).toBeUndefined();
    });
    const fitMs = median(() => {
        const view = fitView(canvas);
        expect(view.zoom).toBeGreaterThanOrEqual(0.2);
        expect(view.zoom).toBeLessThanOrEqual(1.5);
        expect(Number.isFinite(view.x) && Number.isFinite(view.y)).toBe(true);
    });
    const outlineMs = median(() => {
        const lines = canvas.elements.map((element) => previewOf(element));
        expect(lines).toHaveLength(2_000);
        expect(lines.every((line) => line.length > 0)).toBe(true);
    });
    const frames = framesOf(canvas);
    expect(frames).toHaveLength(20);
    const shown = presentationOf(canvas, "f1");
    expect(shown?.title).toBe("Frame 1");
    expect(shown?.canvas.elements).toHaveLength(20);

    // Moving every element is the worst case of a selection drag. The old canvas must stay as it was.
    const ids = canvas.elements.map((element) => element.id);
    const firstBefore = canvas.elements[0]!.at;
    let moved: Canvas | undefined;
    const moveMs = median(() => {
        moved = moveMany(canvas, ids, 10, -5);
        expect(moved.elements).toHaveLength(2_000);
    });
    expect(moved!.elements.find((element) => element.id === "f1")!.at).toEqual({ x: firstBefore.x + 10, y: firstBefore.y - 5, width: firstBefore.width, height: firstBefore.height });
    expect(moved!.elements.find((element) => element.id === "s1")!.at).toEqual({ x: 10, y: -5, width: 220, height: 120 });
    expect(problem(moved!)).toBeUndefined();
    expect(canvas.elements[0]!.at).toEqual(firstBefore);

    // A selection of 500 elements grouped into a frame is the cost of the Group command on a large choice.
    let grouped: Canvas | undefined;
    const groupMs = median(() => {
        const made = groupInFrame(canvas, ids.slice(0, 500));
        grouped = made.canvas;
        expect(made.id).toBe("f21");
    });
    expect(grouped!.elements).toHaveLength(2_001);
    expect(problem(grouped!)).toBeUndefined();

    // Pan and zoom are the camera arithmetic of the editor: 60 pan steps and 20 zoom steps around the middle.
    let camera = fitView(canvas);
    const cameraMs = median(() => {
        camera = fitView(canvas);
        for (let step = 0; step < 60; step += 1) camera = { ...camera, x: camera.x + 7, y: camera.y - 3 };
        for (let step = 0; step < 20; step += 1) {
            const zoom = Math.min(3, Math.max(0.2, camera.zoom * 1.2));
            camera = { zoom, x: 500 - ((500 - camera.x) / camera.zoom) * zoom, y: 300 - ((300 - camera.y) / camera.zoom) * zoom };
        }
        expect(Number.isFinite(camera.x) && Number.isFinite(camera.y) && Number.isFinite(camera.zoom)).toBe(true);
    });
    expect(camera.zoom).toBeGreaterThan(0.2);
    expect(camera.zoom).toBeLessThanOrEqual(3);

    console.log(
        `size: open ${round(problemMs + fitMs + outlineMs)} ms (problem ${round(problemMs)}, fit ${round(fitMs)}, outline ${round(outlineMs)}), ` +
            `move all ${round(moveMs)} ms, group 500 ${round(groupMs)} ms, pan 60 + zoom 20 ${round(cameraMs)} ms`,
    );

    expect(problemMs + fitMs + outlineMs).toBeLessThan(2_000);
    expect(moveMs).toBeLessThan(1_000);
    expect(groupMs).toBeLessThan(1_000);
    expect(cameraMs).toBeLessThan(200);
});

type View = { x: number; y: number; zoom: number };

/** Draws the same SVG the editor draws, at one camera, without a browser. */
const draw = (canvas: Canvas, camera: View): string =>
    renderToStaticMarkup(
        createElement(Surface, {
            canvas,
            camera,
            selectedIds: [],
            isConnecting: false,
            readOnly: true,
            onPick: () => undefined,
            onMove: () => undefined,
            onPan: () => undefined,
            onKey: () => undefined,
        }),
    );

const countOf = (markup: string, needle: string): number => markup.split(needle).length - 1;

/** How many of each kind of element reached the drawn markup. */
const drawnCounts = (markup: string) => ({
    frames: countOf(markup, 'class="canvas-frame"'),
    stickies: countOf(markup, 'class="canvas-sticky"'),
    texts: countOf(markup, 'class="canvas-text-box"'),
    shapes: countOf(markup, 'class="canvas-shape"'),
    cards: countOf(markup, 'class="canvas-card"'),
    inks: countOf(markup, 'class="canvas-ink"'),
    connectors: countOf(markup, 'class="canvas-link-hit"'),
});

/// Scenario: web-canvas: A large canvas
test("2,000 elements are all drawn at fit, pan and zoom, in a usable time", () => {
    const canvas = largeCanvas();
    const fitted = fitView(canvas);
    const expected = { frames: 20, stickies: 1_300, texts: 300, shapes: 200, cards: 100, inks: 60, connectors: 20 };
    const open = draw(canvas, fitted);
    expect(drawnCounts(open)).toEqual(expected);
    expect(Object.values(expected).reduce((all, one) => all + one, 0)).toBe(2_000);

    const panCamera = { x: 140, y: -60, zoom: 1 };
    const zoomCamera = { x: 140, y: -60, zoom: 2.4 };
    const panned = draw(canvas, panCamera);
    const zoomed = draw(canvas, zoomCamera);
    expect(drawnCounts(panned)).toEqual(expected);
    expect(drawnCounts(zoomed)).toEqual(expected);
    expect(panned).toContain('transform="translate(140 -60) scale(1)"');
    expect(zoomed).toContain('transform="translate(140 -60) scale(2.4)"');
    expect(panned).not.toBe(open);
    expect(zoomed).not.toBe(open);

    const drawMs = median(() => {
        const markup = draw(canvas, fitted);
        expect(markup.length).toBeGreaterThan(100_000);
    }, 3);
    const panZoomMs = median(() => {
        draw(canvas, panCamera);
        draw(canvas, zoomCamera);
    }, 3);
    console.log(
        `size render: 2,000 elements ${round(drawMs)} ms (${Math.round(open.length / 1024)} KiB markup); pan + zoom ${round(panZoomMs)} ms`,
    );
    // One drawn frame is the cost of a pan or zoom step, which React runs on the main thread.
    expect(drawMs).toBeLessThan(2_000);
    expect(panZoomMs).toBeLessThan(4_000);
});
