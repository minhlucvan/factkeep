//! Presenting a frame: a full-window read of one frame at a time, with no public link and no editing.

import { useEffect, useRef, useState } from "react";

import { fitView, framesOf, presentationOf, type Canvas } from "./model.ts";
import { Surface } from "./surface.tsx";

/** One frame at a time. Arrows move between frames; Escape closes. A reader may present. */
export function PresentView({ canvas, frameId, onClose, onOpenCard }: { canvas: Canvas; frameId: string; onClose: () => void; onOpenCard?: (key: string) => void }) {
    const frames = framesOf(canvas);
    const start = Math.max(0, frames.findIndex((one) => one.id === frameId));
    const [at, setAt] = useState(start);
    const close = useRef<HTMLButtonElement>(null);
    const current = frames[Math.min(at, Math.max(0, frames.length - 1))];
    const show = current ? presentationOf(canvas, current.id) : undefined;
    useEffect(() => {
        close.current?.focus();
    }, []);
    useEffect(() => {
        const onKey = (event: globalThis.KeyboardEvent): void => {
            if (event.key === "Escape") onClose();
            else if (event.key === "ArrowRight") setAt((now) => Math.min(frames.length - 1, now + 1));
            else if (event.key === "ArrowLeft") setAt((now) => Math.max(0, now - 1));
        };
        window.addEventListener("keydown", onKey);
        return () => window.removeEventListener("keydown", onKey);
    }, [frames.length, onClose]);
    if (!show) return null;
    const camera = fitView(show.canvas);
    return (
        <div className="canvas-present" role="dialog" aria-modal="true" aria-label={`Presenting ${show.title}`}>
            <div className="canvas-present-bar">
                <b>{show.title}</b>
                <span className="soft small">
                    {frames.length > 1 ? `${at + 1} of ${frames.length}` : "1 frame"} · Only people who can open this canvas see it.
                </span>
                <span className="canvas-present-acts">
                    <button type="button" className="button line" disabled={at <= 0} onClick={() => setAt((now) => Math.max(0, now - 1))}>
                        Previous
                    </button>
                    <button type="button" className="button line" disabled={at >= frames.length - 1} onClick={() => setAt((now) => Math.min(frames.length - 1, now + 1))}>
                        Next
                    </button>
                    <button ref={close} type="button" className="button" onClick={onClose}>Close</button>
                </span>
            </div>
            {show.canvas.elements.length === 0 ? (
                <p className="canvas-empty soft">This frame is empty.</p>
            ) : (
                <Surface
                    canvas={show.canvas}
                    camera={camera}
                    selectedIds={[]}
                    isConnecting={false}
                    readOnly
                    onPick={() => undefined}
                    onMove={() => undefined}
                    onPan={() => undefined}
                    onKey={() => undefined}
                    onOpenCard={onOpenCard}
                />
            )}
        </div>
    );
}
