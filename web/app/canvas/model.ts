//! A canvas as the browser holds it: the same shape as `Body::Canvas` format 1, and pure changes to it.
//! Nothing here watches the server or the pointer. A change says what is different and leaves a new value.

import type {
    CanvasAtShown, CanvasElementShown as CanvasElement, CanvasKindShown as CanvasKind, CanvasPointShown as CanvasPoint,
    CanvasShapeShown as CanvasShape, CanvasShown as Canvas,
} from "../../client/shapes.ts";

export type { Canvas, CanvasAtShown as CanvasAt, CanvasElement, CanvasKind, CanvasPoint, CanvasShape };

/** The one shape of canvas that this program reads. */
export const FORMAT = 1;

/** A canvas with nothing on it. */
export const emptyCanvas = (): Canvas => ({ format: FORMAT, elements: [] });

const isFrame = (element: CanvasElement): boolean => "frame" in element.kind;

/** What an element is called in words, and in the outline. */
export function kindName(element: CanvasElement): string {
    if ("text" in element.kind) return "text";
    if ("sticky" in element.kind) return "sticky";
    if ("shape" in element.kind) return `shape (${element.kind.shape.shape})`;
    if ("connector" in element.kind) return "connector";
    if ("ink" in element.kind) return "ink";
    if ("frame" in element.kind) return "frame";
    return "card";
}

/** The words of an element, when it can hold words. A card names a page instead, and ink is only a line. */
export function textOf(element: CanvasElement): string | undefined {
    if ("text" in element.kind) return element.kind.text.text;
    if ("sticky" in element.kind) return element.kind.sticky.text;
    if ("shape" in element.kind) return element.kind.shape.text ?? "";
    if ("connector" in element.kind) return element.kind.connector.text ?? "";
    if ("frame" in element.kind) return element.kind.frame.title;
    return undefined;
}

/** One line for a list of elements. */
export function previewOf(element: CanvasElement, most = 48): string {
    const words = (textOf(element) || kindName(element)).replace(/\s+/g, " ").trim();
    const chars = [...words];
    return chars.length > most ? `${chars.slice(0, most).join("")}…` : words;
}

/** The centre of an element, for a line that ends on it. */
export function centreOf(element: CanvasElement): CanvasPoint {
    return { x: element.at.x + element.at.width / 2, y: element.at.y + element.at.height / 2 };
}

/** Where a line from the middle of an element leaves it, on its way to another point. */
export function edgeOf(element: CanvasElement, towards: CanvasPoint): CanvasPoint {
    const centre = centreOf(element);
    const dx = towards.x - centre.x;
    const dy = towards.y - centre.y;
    if (dx === 0 && dy === 0) return centre;
    const halfWidth = element.at.width / 2 || 1;
    const halfHeight = element.at.height / 2 || 1;
    let ratio: number;
    if ("shape" in element.kind && element.kind.shape.shape === "ellipse") {
        ratio = 1 / Math.hypot(dx / halfWidth, dy / halfHeight);
    } else if ("shape" in element.kind && element.kind.shape.shape === "diamond") {
        ratio = 1 / (Math.abs(dx) / halfWidth + Math.abs(dy) / halfHeight);
    } else {
        ratio = 1 / Math.max(Math.abs(dx) / halfWidth, Math.abs(dy) / halfHeight);
    }
    return { x: centre.x + dx * ratio, y: centre.y + dy * ratio };
}

/** The smallest box around all that can be drawn, connectors left out because they end on other elements. */
export function boundsOf(canvas: Canvas): { x: number; y: number; width: number; height: number } | undefined {
    let box: { x: number; y: number; width: number; height: number } | undefined;
    for (const element of canvas.elements) {
        if ("connector" in element.kind) continue;
        const { x, y, width, height } = element.at;
        if (!box) box = { x, y, width, height };
        else {
            const right = Math.max(box.x + box.width, x + width);
            const bottom = Math.max(box.y + box.height, y + height);
            box = { x: Math.min(box.x, x), y: Math.min(box.y, y), width: right - Math.min(box.x, x), height: bottom - Math.min(box.y, y) };
        }
    }
    return box;
}

/** Where the camera stands so that all of the canvas is in the window. */
export function fitView(canvas: Canvas, viewport = { width: 1000, height: 600 }): { x: number; y: number; zoom: number } {
    const box = boundsOf(canvas);
    if (!box) return { x: 0, y: 0, zoom: 1 };
    const margin = 72;
    const fit = Math.min((viewport.width - margin * 2) / Math.max(box.width, 1), (viewport.height - margin * 2) / Math.max(box.height, 1));
    const zoom = Math.min(1.5, Math.max(0.2, fit));
    return {
        x: viewport.width / 2 - (box.x + box.width / 2) * zoom,
        y: viewport.height / 2 - (box.y + box.height / 2) * zoom,
        zoom,
    };
}

/** What is wrong with the canvas, if anything. The same rules as `Canvas::problem` on the server. */
export function problem(canvas: Canvas): string | undefined {
    if (canvas.format !== FORMAT) return `only canvas format ${FORMAT} is read, not ${canvas.format}`;
    const seen = new Set<string>();
    for (const element of canvas.elements) {
        if (!element.id) return "a canvas element has an empty id";
        if (seen.has(element.id)) return `two canvas elements have the id \`${element.id}\``;
        seen.add(element.id);
    }
    const frames = new Set(canvas.elements.filter(isFrame).map((element) => element.id));
    for (const element of canvas.elements) {
        if (element.frame !== undefined) {
            if (element.frame === element.id) return `the element \`${element.id}\` is in itself as a frame`;
            if (!frames.has(element.frame)) return `the element \`${element.id}\` is in \`${element.frame}\`, which is not a frame`;
        }
        if ("connector" in element.kind) {
            for (const end of [element.kind.connector.from, element.kind.connector.to]) {
                if (!seen.has(end)) return `the connector \`${element.id}\` names \`${end}\`, which is not an element of the canvas`;
            }
        }
    }
    return undefined;
}

/** A new id that no element of this canvas has. It begins at 1 and stays short. */
export function nextId(canvas: Canvas, prefix: string): string {
    const taken = new Set(canvas.elements.map((element) => element.id));
    let number = 1;
    while (taken.has(`${prefix}${number}`)) number += 1;
    return `${prefix}${number}`;
}

const element = (id: string, at: CanvasAtShown, kind: CanvasKind, frame?: string): CanvasElement => ({ id, ...(frame !== undefined && frame !== "" && { frame }), at, kind });

/** Adds a sticky note with its top left at `x`, `y`. */
export function addSticky(canvas: Canvas, x: number, y: number, frame?: string): { canvas: Canvas; id: string } {
    const id = nextId(canvas, "s");
    return { canvas: { ...canvas, elements: [...canvas.elements, element(id, { x, y, width: 220, height: 120 }, { sticky: { text: "" } }, frame)] }, id };
}

/** Adds a block of text with its top left at `x`, `y`. */
export function addText(canvas: Canvas, x: number, y: number, frame?: string): { canvas: Canvas; id: string } {
    const id = nextId(canvas, "t");
    return { canvas: { ...canvas, elements: [...canvas.elements, element(id, { x, y, width: 300, height: 72 }, { text: { text: "" } }, frame)] }, id };
}

/** Adds a shape with its top left at `x`, `y`. */
export function addShape(canvas: Canvas, x: number, y: number, shape: CanvasShape = "rectangle", frame?: string): { canvas: Canvas; id: string } {
    const id = nextId(canvas, "h");
    return { canvas: { ...canvas, elements: [...canvas.elements, element(id, { x, y, width: 180, height: 100 }, { shape: { shape, text: "" } }, frame)] }, id };
}

/** Adds a frame with its top left at `x`, `y`. A frame is never inside another frame. */
export function addFrame(canvas: Canvas, x: number, y: number, title = "Frame"): { canvas: Canvas; id: string } {
    const id = nextId(canvas, "f");
    return { canvas: { ...canvas, elements: [...canvas.elements, element(id, { x, y, width: 800, height: 560 }, { frame: { title } })] }, id };
}

/** Adds a line from one element to another. It adds nothing when an end is missing or both ends are the same. */
export function addConnector(canvas: Canvas, from: string, to: string): { canvas: Canvas; id?: string } {
    if (from === to) return { canvas };
    const source = canvas.elements.find((element) => element.id === from);
    const target = canvas.elements.find((element) => element.id === to);
    if (!source || !target) return { canvas };
    const already = canvas.elements.some((element) => "connector" in element.kind && element.kind.connector.from === from && element.kind.connector.to === to);
    if (already) return { canvas };
    const id = nextId(canvas, "c");
    const one = centreOf(source);
    const other = centreOf(target);
    const at = { x: Math.min(one.x, other.x), y: Math.min(one.y, other.y), width: Math.abs(one.x - other.x), height: Math.abs(one.y - other.y) };
    return { canvas: { ...canvas, elements: [...canvas.elements, element(id, at, { connector: { from, to } })] }, id };
}

/** Moves one element by a little. A frame brings all that is in it. */
export function moveBy(canvas: Canvas, id: string, dx: number, dy: number): Canvas {
    if (dx === 0 && dy === 0) return canvas;
    const target = canvas.elements.find((element) => element.id === id);
    if (!target) return canvas;
    const follows = new Set([id]);
    if (isFrame(target)) for (const element of canvas.elements) if (element.frame === id) follows.add(element.id);
    return { ...canvas, elements: canvas.elements.map((element) => (follows.has(element.id) ? { ...element, at: { ...element.at, x: element.at.x + dx, y: element.at.y + dy } } : element)) };
}

/** Puts words in an element that holds them. A frame's words are its title. */
export function setText(canvas: Canvas, id: string, text: string): Canvas {
    return {
        ...canvas,
        elements: canvas.elements.map((element) => {
            if (element.id !== id) return element;
            if ("text" in element.kind) return { ...element, kind: { text: { text } } };
            if ("sticky" in element.kind) return { ...element, kind: { sticky: { text } } };
            if ("shape" in element.kind) return { ...element, kind: { shape: { ...element.kind.shape, text } } };
            if ("connector" in element.kind) return { ...element, kind: { connector: { ...element.kind.connector, text } } };
            if ("frame" in element.kind) return { ...element, kind: { frame: { title: text } } };
            return element;
        }),
    };
}

/** Takes one element away. A connector that ends on it goes too, and what was in a frame stays, without a frame. */
export function removeElement(canvas: Canvas, id: string): Canvas {
    const elements: CanvasElement[] = [];
    for (const element of canvas.elements) {
        if (element.id === id) continue;
        if ("connector" in element.kind && (element.kind.connector.from === id || element.kind.connector.to === id)) continue;
        if (element.frame === id) {
            elements.push({ id: element.id, at: element.at, kind: element.kind });
        } else elements.push(element);
    }
    return { ...canvas, elements };
}

/** The frames of a canvas, in drawing order. */
export function framesOf(canvas: Canvas): CanvasElement[] {
    return canvas.elements.filter(isFrame);
}

/** Moves several elements together. A selected frame brings its children, each moved once. */
export function moveMany(canvas: Canvas, ids: readonly string[], dx: number, dy: number): Canvas {
    if (dx === 0 && dy === 0 || ids.length === 0) return canvas;
    const moves = new Set(ids);
    for (const id of ids) {
        const one = canvas.elements.find((element) => element.id === id);
        if (one && isFrame(one)) {
            for (const element of canvas.elements) if (element.frame === id) moves.add(element.id);
        }
    }
    return { ...canvas, elements: canvas.elements.map((element) => (moves.has(element.id) ? { ...element, at: { ...element.at, x: element.at.x + dx, y: element.at.y + dy } } : element)) };
}

/** Puts the chosen elements into a new frame around them. Frames are not put into another frame. */
export function groupInFrame(canvas: Canvas, ids: readonly string[], title = "Group"): { canvas: Canvas; id?: string } {
    const chosen = canvas.elements.filter((element) => ids.includes(element.id) && !isFrame(element));
    if (chosen.length === 0) return { canvas };
    const box = chosen.reduce(
        (all, element) => ({
            x: Math.min(all.x, element.at.x),
            y: Math.min(all.y, element.at.y),
            right: Math.max(all.right, element.at.x + element.at.width),
            bottom: Math.max(all.bottom, element.at.y + element.at.height),
        }),
        { x: Number.POSITIVE_INFINITY, y: Number.POSITIVE_INFINITY, right: Number.NEGATIVE_INFINITY, bottom: Number.NEGATIVE_INFINITY },
    );
    const id = nextId(canvas, "f");
    const frame = element(id, { x: box.x - 40, y: box.y - 70, width: box.right - box.x + 80, height: box.bottom - box.y + 110 }, { frame: { title } });
    const inside = new Set(chosen.map((element) => element.id));
    return {
        canvas: {
            ...canvas,
            elements: [...canvas.elements.map((element) => (inside.has(element.id) ? { ...element, frame: id } : element)), frame],
        },
        id,
    };
}

/** What a presentation of one frame shows: the frame title and its children, with connectors between them. */
export function presentationOf(canvas: Canvas, frameId: string): { title: string; canvas: Canvas } | undefined {
    const frame = canvas.elements.find((element) => element.id === frameId);
    if (!frame || !("frame" in frame.kind)) return undefined;
    const inside = new Set(canvas.elements.filter((element) => element.frame === frameId).map((element) => element.id));
    const elements = canvas.elements.filter((element) => {
        if (inside.has(element.id)) return true;
        return "connector" in element.kind && inside.has(element.kind.connector.from) && inside.has(element.kind.connector.to);
    });
    return { title: frame.kind.frame.title, canvas: { format: canvas.format, elements } };
}

/** The smallest frame that holds this point, if any. A frame inside another one is the one that is chosen. */
export function frameAt(canvas: Canvas, point: CanvasPoint): string | undefined {
    const frames = canvas.elements.filter(isFrame);
    for (let at = frames.length - 1; at >= 0; at -= 1) {
        const frame = frames[at]!;
        if (point.x >= frame.at.x && point.x <= frame.at.x + frame.at.width && point.y >= frame.at.y && point.y <= frame.at.y + frame.at.height) return frame.id;
    }
    return undefined;
}

const overlaps = (one: CanvasAtShown, other: CanvasAtShown): boolean =>
    one.x < other.x + other.width && other.x < one.x + one.width && one.y < other.y + other.height && other.y < one.y + one.height;

/** Where a new element may stand, with the frame that will hold it. Nothing is put on top of another element. */
export type Spot = { x: number; y: number; frame?: string };

export function addSpot(canvas: Canvas, frame: string | undefined, centre: CanvasPoint, width: number, height: number): Spot {
    if (frame) {
        const holder = canvas.elements.find((element) => element.id === frame);
        if (holder && isFrame(holder)) {
            const inside = canvas.elements.filter((element) => element.frame === frame);
            const stepX = width + 24;
            const stepY = height + 24;
            const firstX = holder.at.x + 36;
            const firstY = holder.at.y + 62;
            for (let row = 0; row < 6; row += 1) {
                for (let col = 0; col < 6; col += 1) {
                    const x = firstX + col * stepX;
                    const y = firstY + row * stepY;
                    if (x + width > holder.at.x + holder.at.width - 16 || y + height > holder.at.y + holder.at.height - 16) continue;
                    const here = { x, y, width, height };
                    if (!inside.some((element) => overlaps(here, element.at))) return { x, y, frame };
                }
            }
            // No room in the frame. The new thing stands beside it, outside any frame.
        }
    }
    const taken = canvas.elements.filter((element) => element.frame === undefined);
    const slots: { col: number; row: number; distance: number }[] = [];
    for (let row = -3; row <= 3; row += 1) for (let col = -3; col <= 3; col += 1) slots.push({ col, row, distance: col * col + row * row });
    slots.sort((one, other) => one.distance - other.distance || Math.abs(one.row) - Math.abs(other.row) || Math.abs(one.col) - Math.abs(other.col) || one.row - other.row || one.col - other.col);
    for (const slot of slots) {
        const x = centre.x - width / 2 + slot.col * (width + 24);
        const y = centre.y - height / 2 + slot.row * (height + 24);
        const here = { x, y, width, height };
        if (!taken.some((element) => overlaps(here, element.at))) return { x, y };
    }
    return { x: centre.x - width / 2, y: centre.y - height / 2 };
}

/** What is worth saying when a canvas is opened, before anyone draws. */
export const EMPTY_HINT = "Nothing is on this canvas yet. Add a sticky note or some text, then save it.";

/** Wraps the words of one element for a text drawn on the canvas. An empty line stays one line. */
export function linesOf(text: string, most: number): string[] {
    const limit = Math.max(1, Math.floor(most));
    const out: string[] = [];
    for (const raw of text.replace(/\r\n?/g, "\n").split("\n")) {
        if (!raw) {
            out.push("");
            continue;
        }
        let line = "";
        for (const word of raw.split(/\s+/).filter(Boolean)) {
            if (word.length > limit) {
                if (line) {
                    out.push(line);
                    line = "";
                }
                let rest = word;
                while (rest.length > limit) {
                    out.push(rest.slice(0, limit));
                    rest = rest.slice(limit);
                }
                line = rest;
                continue;
            }
            if (!line) line = word;
            else if (line.length + 1 + word.length <= limit) line += ` ${word}`;
            else {
                out.push(line);
                line = word;
            }
        }
        out.push(line);
    }
    return out;
}
