//! The seam between the editor and the canvas engine. The production engine is the native SVG model in model.ts.

import {
    addConnector, addFrame, addShape, addSpot, addSticky, addText, framesOf, groupInFrame, moveMany, presentationOf,
    removeElement, setText, type Canvas, type CanvasElement, type CanvasShape, type Spot,
} from "./model.ts";

/** What the editor may ask of a canvas engine. Nothing here knows the server or the pointer. */
export interface CanvasEngine {
    addSticky(canvas: Canvas, x: number, y: number, frame?: string): { canvas: Canvas; id: string };
    addText(canvas: Canvas, x: number, y: number, frame?: string): { canvas: Canvas; id: string };
    addShape(canvas: Canvas, x: number, y: number, shape?: CanvasShape, frame?: string): { canvas: Canvas; id: string };
    addFrame(canvas: Canvas, x: number, y: number, title?: string): { canvas: Canvas; id: string };
    addConnector(canvas: Canvas, from: string, to: string): { canvas: Canvas; id?: string };
    spot(canvas: Canvas, frame: string | undefined, centre: { x: number; y: number }, width: number, height: number): Spot;
    move(canvas: Canvas, ids: readonly string[], dx: number, dy: number): Canvas;
    setText(canvas: Canvas, id: string, text: string): Canvas;
    remove(canvas: Canvas, id: string): Canvas;
    group(canvas: Canvas, ids: readonly string[], title?: string): { canvas: Canvas; id?: string };
    frames(canvas: Canvas): CanvasElement[];
    present(canvas: Canvas, frameId: string): { title: string; canvas: Canvas } | undefined;
}

/** The native engine: the same shape as Body::Canvas format 1, with pure changes. */
export const nativeEngine: CanvasEngine = {
    addSticky,
    addText,
    addShape,
    addFrame,
    addConnector,
    spot: addSpot,
    move: moveMany,
    setText,
    remove: removeElement,
    group: groupInFrame,
    frames: framesOf,
    present: presentationOf,
};

/** Whether this person may change this version: only the newest, and only someone who may write. */
export const mayEditCanvas = (role: string, version: number, latest: number): boolean => role !== "read" && version === latest;

/** Where a page or a task opens. */
export const canvasPageAddress = (key: string): string => "/w/" + key;

/** Where a thing that a card names opens: a task has the task address, everything else the page address. */
export const canvasThingAddress = (key: string): string =>
    key.startsWith("sys/tasks/") ? "/t/" + key.slice("sys/tasks/".length) : canvasPageAddress(key);

/** The one request that saves a canvas: one version, from the version that was read. */
export const saveRequest = (review: { key: string; version: number }, artifact: Record<string, unknown>, title: string, canvas: Canvas) => ({
    artifacts: [{ key: review.key, saw: review.version, artifact: { _artifact: { ...artifact, title: title.trim() || "Untitled canvas", body: { canvas } } } }],
});

/** What the editor says when a save fails: never that it was saved. After a moved version it says to load the newer one. */
export type SaveNotice = { tone: "error" | "conflict"; words: string };
export const saveNotice = (isMoved: boolean, why: string): SaveNotice =>
    isMoved
        ? { tone: "conflict", words: "Someone else saved a newer version. Nothing from this tab was saved. Load the newer version, and make your change there." }
        : { tone: "error", words: "This canvas is not saved. " + why };

/** Saves one version of the canvas. It says saved only when the store took it; a failed save says that nothing was saved. */
export async function saveCanvas(
    act: (path: string, body: unknown, touches: readonly string[]) => Promise<unknown>,
    review: { key: string; version: number },
    artifact: Record<string, unknown>,
    title: string,
    canvas: Canvas,
    touches: readonly string[],
    isMoved: (error: unknown) => boolean,
    why: (error: unknown) => string,
): Promise<{ ok: true } | { ok: false; notice: SaveNotice }> {
    try {
        await act("/v1/team/push", saveRequest(review, artifact, title, canvas), touches);
        return { ok: true };
    } catch (error) {
        return { ok: false, notice: saveNotice(isMoved(error), why(error)) };
    }
}

type LeavingTarget = { addEventListener: (name: string, run: () => void) => void; removeEventListener: (name: string, run: () => void) => void };
type LeavingDocument = LeavingTarget & { readonly visibilityState: string };

/** Tries a checkpoint when the tab or the canvas goes away, if something is not saved. Returns the stop function. */
export function watchLeaving(isDirty: () => boolean, save: () => void, win: LeavingTarget, doc: LeavingDocument): () => void {
    const checkpoint = (): void => {
        if (isDirty()) save();
    };
    const onHide = (): void => {
        if (doc.visibilityState === "hidden") checkpoint();
    };
    win.addEventListener("pagehide", checkpoint);
    doc.addEventListener("visibilitychange", onHide);
    return () => {
        win.removeEventListener("pagehide", checkpoint);
        doc.removeEventListener("visibilitychange", onHide);
        checkpoint();
    };
}
