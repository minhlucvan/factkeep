import { expect, test } from "vitest";

import { addConnector, addFrame, addShape, addSpot, addSticky, addText, boundsOf, edgeOf, emptyCanvas, fitView, frameAt, framesOf, groupInFrame, kindName, linesOf, moveBy, moveMany, nextId, presentationOf, previewOf, problem, removeElement, setText, textOf } from "./model.ts";

/// Scenario: web-canvas: The text outline
test("a new canvas has nothing on it and no problem", () => {
    const canvas = emptyCanvas();
    expect(canvas).toEqual({ format: 1, elements: [] });
    expect(problem(canvas)).toBeUndefined();
    expect(nextId(canvas, "s")).toBe("s1");
    expect(boundsOf(canvas)).toBeUndefined();
});

test("adding and changing elements keeps their ids, and the canvas stays valid", () => {
    let canvas = emptyCanvas();
    const sticky = addSticky(canvas, 10, 20);
    canvas = sticky.canvas;
    expect(sticky.id).toBe("s1");
    expect(textOf(canvas.elements[0]!)).toBe("");
    const text = addText(canvas, 100, 100);
    canvas = text.canvas;
    expect(text.id).toBe("t1");
    canvas = setText(canvas, "s1", "Who is it for?");
    expect(textOf(canvas.elements[0]!)).toBe("Who is it for?");
    expect(kindName(canvas.elements[0]!)).toBe("sticky");
    expect(previewOf(canvas.elements[0]!)).toBe("Who is it for?");
    expect(problem(canvas)).toBeUndefined();
    // A second sticky gets the next id, and the first keeps its own.
    const again = addSticky(canvas, 30, 40);
    expect(again.id).toBe("s2");
    expect(again.canvas.elements[0]!.id).toBe("s1");
    expect(problem(again.canvas)).toBeUndefined();
});

test("a frame holds what is in it, moves it, and lets it go when removed", () => {
    let canvas = emptyCanvas();
    const frame = addFrame(canvas, 100, 100, "Discovery");
    canvas = frame.canvas;
    const inside = addSticky(canvas, 140, 160, frame.id);
    canvas = inside.canvas;
    expect(canvas.elements.find((one) => one.id === inside.id)?.frame).toBe(frame.id);
    const moved = moveBy(canvas, frame.id, 50, -20);
    expect(moved.elements.find((one) => one.id === frame.id)?.at).toEqual({ x: 150, y: 80, width: 800, height: 560 });
    expect(moved.elements.find((one) => one.id === inside.id)?.at).toEqual({ x: 190, y: 140, width: 220, height: 120 });
    const childMoved = moveBy(moved, inside.id, 5, 5);
    expect(childMoved.elements.find((one) => one.id === frame.id)?.at.x).toBe(150);
    const without = removeElement(childMoved, frame.id);
    expect(without.elements.map((one) => one.id)).toEqual([inside.id]);
    expect(without.elements[0]!.frame).toBeUndefined();
    expect(problem(without)).toBeUndefined();
});

test("a connector ends on elements that are there, and goes when an end goes", () => {
    let canvas = emptyCanvas();
    canvas = addSticky(canvas, 0, 0).canvas;
    canvas = addSticky(canvas, 300, 0).canvas;
    const made = addConnector(canvas, "s1", "s2");
    canvas = made.canvas;
    expect(made.id).toBe("c1");
    expect(canvas.elements[2]!.kind).toEqual({ connector: { from: "s1", to: "s2" } });
    // The same line twice is one line; a line to itself or to nothing is refused.
    expect(addConnector(canvas, "s1", "s2").id).toBeUndefined();
    expect(addConnector(canvas, "s1", "s1").canvas).toBe(canvas);
    expect(addConnector(canvas, "s1", "nope").canvas).toBe(canvas);
    expect(problem(canvas)).toBeUndefined();
    const gone = removeElement(canvas, "s2");
    expect(gone.elements.map((one) => one.id)).toEqual(["s1"]);
    expect(problem(gone)).toBeUndefined();
});

test("the canvas refuses what the server refuses", () => {
    const good = addSticky(emptyCanvas(), 0, 0).canvas;
    expect(problem({ ...good, format: 2 })).toMatch(/format 1/);
    expect(problem({ ...good, elements: [{ ...good.elements[0]!, id: "" }] })).toMatch(/empty id/);
    expect(problem({ ...good, elements: [good.elements[0]!, good.elements[0]!] })).toMatch(/the id/);
    const badFrame = { ...good.elements[0]!, frame: "nope" };
    expect(problem({ ...good, elements: [badFrame] })).toMatch(/not a frame/);
    const inSelf = { ...good.elements[0]!, kind: { frame: { title: "One" } } as const, frame: "s1" };
    expect(problem({ ...good, elements: [inSelf] })).toMatch(/itself/);
    const dangling = { id: "c1", at: { x: 0, y: 0, width: 1, height: 1 }, kind: { connector: { from: "s1", to: "s2" } } } as const;
    expect(problem({ ...good, elements: [good.elements[0]!, dangling] })).toMatch(/not an element/);
});

test("a new element lands at the centre or inside the selected frame, away from earlier ones", () => {
    let canvas = emptyCanvas();
    expect(addSpot(canvas, undefined, { x: 500, y: 300 }, 220, 120)).toEqual({ x: 390, y: 240 });
    const frame = addFrame(canvas, 100, 100);
    canvas = frame.canvas;
    expect(addSpot(canvas, frame.id, { x: 500, y: 300 }, 220, 120)).toEqual({ x: 136, y: 162, frame: frame.id });
    canvas = addSticky(canvas, 136, 162, frame.id).canvas;
    expect(addSpot(canvas, frame.id, { x: 500, y: 300 }, 220, 120)).toEqual({ x: 380, y: 162, frame: frame.id });
    for (let row = 0; row < 3; row += 1) for (let col = 0; col < 3; col += 1) canvas = addSticky(canvas, 136 + col * 244, 162 + row * 144, frame.id).canvas;
    // A frame with no room lets the new thing stand beside it, not on top of it.
    const beside = addSpot(canvas, frame.id, { x: 500, y: 300 }, 220, 120);
    expect(beside.frame).toBeUndefined();
    const holder = canvas.elements.find((one) => one.id === frame.id)!.at;
    expect(beside.x < holder.x + holder.width && holder.x < beside.x + 220 && beside.y < holder.y + holder.height && holder.y < beside.y + 120).toBe(false);
});

test("a line to an element ends on its edge, and not under it", () => {
    const sticky = addSticky(emptyCanvas(), 0, 0).canvas.elements[0]!;
    expect(edgeOf(sticky, { x: 300, y: 60 })).toEqual({ x: 220, y: 60 });
    const ellipse = addShape(emptyCanvas(), 0, 0, "ellipse").canvas.elements[0]!;
    expect(edgeOf(ellipse, { x: 200, y: 50 })).toEqual({ x: 180, y: 50 });
    const diamond = addShape(emptyCanvas(), 0, 0, "diamond").canvas.elements[0]!;
    const edge = edgeOf(diamond, { x: 200, y: 100 });
    expect(edge.x).toBeCloseTo(139.5, 5);
    expect(edge.y).toBeCloseTo(72.5, 5);
    // A point in the middle has no direction, and the middle is the answer.
    expect(edgeOf(sticky, { x: 110, y: 60 })).toEqual({ x: 110, y: 60 });
});

test("a point picks the frame it stands in, and nothing picks a frame that is not there", () => {
    let canvas = emptyCanvas();
    const frame = addFrame(canvas, 100, 100, "One");
    canvas = frame.canvas;
    expect(frameAt(canvas, { x: 500, y: 300 })).toBe(frame.id);
    expect(frameAt(canvas, { x: 50, y: 50 })).toBeUndefined();
    expect(frameAt(emptyCanvas(), { x: 0, y: 0 })).toBeUndefined();
});

test("the whole canvas fits in the window, and a shape says what it is", () => {
    let canvas = emptyCanvas();
    canvas = addShape(canvas, 100, 100).canvas;
    canvas = addSticky(canvas, 1000, 700).canvas;
    const view = fitView(canvas);
    expect(view.zoom).toBeGreaterThan(0);
    const box = boundsOf(canvas)!;
    expect(view.x + box.x * view.zoom).toBeGreaterThanOrEqual(0);
    expect(view.x + (box.x + box.width) * view.zoom).toBeLessThanOrEqual(1000);
    expect(view.y + box.y * view.zoom).toBeGreaterThanOrEqual(0);
    expect(view.y + (box.y + box.height) * view.zoom).toBeLessThanOrEqual(600);
    expect(kindName(canvas.elements[0]!)).toBe("shape (rectangle)");
    expect(textOf(canvas.elements[0]!)).toBe("");
});

test("words are wrapped to a line, and an empty line stays empty", () => {
    expect(linesOf("one two three four", 9)).toEqual(["one two", "three", "four"]);
    expect(linesOf("one\n\ntwo", 20)).toEqual(["one", "", "two"]);
    expect(linesOf("abcdefghij", 4)).toEqual(["abcd", "efgh", "ij"]);
    expect(linesOf("", 20)).toEqual([""]);
});

/// Scenario: web-canvas: A selection moves together
test("several selected elements move together, and a frame brings its children once", () => {
    let canvas = emptyCanvas();
    canvas = addFrame(canvas, 0, 0).canvas;
    canvas = addSticky(canvas, 10, 20, "f1").canvas;
    canvas = addText(canvas, 100, 100).canvas;
    canvas = addShape(canvas, 300, 300).canvas;
    const moved = moveMany(canvas, ["s1", "t1"], 5, 7);
    expect(moved.elements.find((one) => one.id === "s1")!.at).toMatchObject({ x: 15, y: 27 });
    expect(moved.elements.find((one) => one.id === "t1")!.at).toMatchObject({ x: 105, y: 107 });
    expect(moved.elements.find((one) => one.id === "h1")!.at).toMatchObject({ x: 300, y: 300 });
    const whole = moveMany(canvas, ["f1", "s1"], 3, 4);
    expect(whole.elements.find((one) => one.id === "f1")!.at).toMatchObject({ x: 3, y: 4 });
    expect(whole.elements.find((one) => one.id === "s1")!.at).toMatchObject({ x: 13, y: 24 });
});

test("a group is a frame around the chosen elements, and frames are never grouped into frames", () => {
    let canvas = emptyCanvas();
    canvas = addSticky(canvas, 10, 20).canvas;
    canvas = addText(canvas, 200, 80).canvas;
    const grouped = groupInFrame(canvas, ["s1", "t1"]);
    expect(grouped.id).toBe("f1");
    const frame = grouped.canvas.elements.find((one) => one.id === "f1")!;
    expect("frame" in frame.kind).toBe(true);
    expect(frame.at).toMatchObject({ x: -30, y: -50, width: 570, height: 242 });
    expect(grouped.canvas.elements.find((one) => one.id === "s1")!.frame).toBe("f1");
    expect(grouped.canvas.elements.find((one) => one.id === "t1")!.frame).toBe("f1");
    expect(problem(grouped.canvas)).toBeUndefined();
    expect(groupInFrame(grouped.canvas, ["f1"]).canvas).toEqual(grouped.canvas);
});

test("presenting a frame shows its children and the connectors between them, and nothing outside", () => {
    let canvas = emptyCanvas();
    canvas = addFrame(canvas, 0, 0, "Launch").canvas;
    canvas = addSticky(canvas, 10, 20, "f1").canvas;
    canvas = addText(canvas, 200, 80, "f1").canvas;
    canvas = addSticky(canvas, 900, 900).canvas;
    const linked = addConnector(canvas, "s1", "t1");
    canvas = linked.canvas;
    expect(framesOf(canvas).map((one) => one.id)).toEqual(["f1"]);
    const show = presentationOf(canvas, "f1")!;
    expect(show.title).toBe("Launch");
    expect(show.canvas.elements.map((one) => one.id).sort()).toEqual(["c1", "s1", "t1"]);
    expect(show.canvas.elements.some((one) => one.id === "f1")).toBe(false);
    expect(presentationOf(canvas, "missing")).toBeUndefined();
});
