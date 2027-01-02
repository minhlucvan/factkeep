//! The drawing part of a canvas: frames, stickies, text, shapes, cards, ink and connectors.
//! It knows the pointer, and nothing of the server. The editor around it says what a change means.

import { useRef, useState, type KeyboardEvent, type PointerEvent as ReactPointerEvent } from "react";

import { centreOf, edgeOf, kindName, linesOf, previewOf, type Canvas, type CanvasElement } from "./model.ts";

/** Where the camera looks: an offset in the viewBox, and how much one world unit is. */
export type Camera = { x: number; y: number; zoom: number };

const WIDTH = 1000;
const HEIGHT = 600;

type Props = {
    canvas: Canvas;
    camera: Camera;
    selectedIds: readonly string[];
    isConnecting: boolean;
    readOnly: boolean;
    /** Open comments per element, by stable ID, to draw as pins. */
    pins?: ReadonlyMap<string, number>;
    /** The state of a task that a card names, by task key. */
    taskStates?: ReadonlyMap<string, string>;
    onPick: (id: string | undefined, additive?: boolean) => void;
    onMove: (id: string, dx: number, dy: number) => void;
    onPan: (dx: number, dy: number) => void;
    /** A key on the drawing itself. The editor handles deleting and moving with the arrows. */
    onKey: (event: KeyboardEvent<SVGSVGElement>) => void;
    /** A card opens its page. */
    onOpenCard?: (key: string) => void;
};

type Drag = { id: string; pointerId: number; last: { x: number; y: number }; moved: boolean };
type Pan = { pointerId: number; lastX: number; lastY: number; moved: boolean };

export function Surface({ canvas, camera, selectedIds, isConnecting, readOnly, pins, taskStates, onPick, onMove, onPan, onKey, onOpenCard }: Props) {
    const svg = useRef<SVGSVGElement>(null);
    const drag = useRef<Drag | undefined>(undefined);
    const pan = useRef<Pan | undefined>(undefined);
    const [isDragging, setIsDragging] = useState(false);
    const byId = new Map(canvas.elements.map((element) => [element.id, element]));

    /** A point of the pointer in the places where the elements stand. */
    const worldAt = (clientX: number, clientY: number): { x: number; y: number } => {
        const board = svg.current;
        if (!board) return { x: 0, y: 0 };
        const rect = board.getBoundingClientRect();
        const x = ((clientX - rect.left) / rect.width) * WIDTH;
        const y = ((clientY - rect.top) / rect.height) * HEIGHT;
        return { x: (x - camera.x) / camera.zoom, y: (y - camera.y) / camera.zoom };
    };

    const pickElement = (event: ReactPointerEvent<SVGGElement>, id: string): void => {
        event.stopPropagation();
        if (isConnecting) {
            onPick(id);
            return;
        }
        onPick(id, event.shiftKey);
        if (readOnly || event.button !== 0) return;
        const board = svg.current;
        if (!board) return;
        event.preventDefault();
        board.setPointerCapture(event.pointerId);
        drag.current = { id, pointerId: event.pointerId, last: worldAt(event.clientX, event.clientY), moved: false };
        setIsDragging(true);
    };

    /** A connector is picked, not dragged. */
    const pickOne = (event: ReactPointerEvent<SVGElement>, id: string): void => {
        event.stopPropagation();
        onPick(id);
    };

    const beginPan = (event: ReactPointerEvent<SVGRectElement>): void => {
        if (isConnecting) {
            onPick(undefined);
            return;
        }
        if (event.button !== 0) return;
        const board = svg.current;
        if (!board) return;
        event.preventDefault();
        board.setPointerCapture(event.pointerId);
        pan.current = { pointerId: event.pointerId, lastX: event.clientX, lastY: event.clientY, moved: false };
        setIsDragging(true);
    };

    const movePointer = (event: ReactPointerEvent<SVGSVGElement>): void => {
        const moving = drag.current;
        if (moving && moving.pointerId === event.pointerId) {
            const now = worldAt(event.clientX, event.clientY);
            const dx = now.x - moving.last.x;
            const dy = now.y - moving.last.y;
            if (dx === 0 && dy === 0) return;
            moving.last = now;
            moving.moved = true;
            onMove(moving.id, dx, dy);
            return;
        }
        const panning = pan.current;
        const board = svg.current;
        if (!panning || !board || panning.pointerId !== event.pointerId) return;
        const rect = board.getBoundingClientRect();
        const dx = ((event.clientX - panning.lastX) / rect.width) * WIDTH;
        const dy = ((event.clientY - panning.lastY) / rect.height) * HEIGHT;
        if (dx === 0 && dy === 0) return;
        panning.lastX = event.clientX;
        panning.lastY = event.clientY;
        panning.moved = true;
        onPan(dx, dy);
    };

    const endPointer = (event: ReactPointerEvent<SVGSVGElement>, isCancel: boolean): void => {
        const board = svg.current;
        if (drag.current?.pointerId === event.pointerId) drag.current = undefined;
        const panning = pan.current;
        if (panning?.pointerId === event.pointerId) {
            pan.current = undefined;
            // A press on the empty canvas clears the choice, unless it was a drag.
            if (!isCancel && !panning.moved && !isConnecting) onPick(undefined);
        }
        if (board?.hasPointerCapture(event.pointerId)) board.releasePointerCapture(event.pointerId);
        setIsDragging(false);
    };

    const frames = canvas.elements.filter((element) => "frame" in element.kind);
    const connectors = canvas.elements.filter((element) => "connector" in element.kind);
    const ink = canvas.elements.filter((element) => "ink" in element.kind);
    const others = canvas.elements.filter((element) => !("frame" in element.kind) && !("connector" in element.kind) && !("ink" in element.kind));

    const frameOf = (element: CanvasElement): string => ("frame" in element.kind ? element.kind.frame.title : "");

    return (
        <svg
            ref={svg}
            className={isDragging ? "canvas-board is-dragging" : "canvas-board"}
            viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
            role="application"
            tabIndex={0}
            aria-label="Canvas drawing. Use the outline below to pick an element with the keyboard."
            onPointerMove={movePointer}
            onPointerUp={(event) => endPointer(event, false)}
            onPointerCancel={(event) => endPointer(event, true)}
            onKeyDown={onKey}
        >
            <defs>
                <marker id="canvas-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                    <path d="M0 0L10 5L0 10z" className="canvas-arrow-head" />
                </marker>
            </defs>
            <rect className="canvas-backdrop" x={0} y={0} width={WIDTH} height={HEIGHT} onPointerDown={beginPan} />
            <g transform={`translate(${camera.x} ${camera.y}) scale(${camera.zoom})`}>
                {frames.map((element) => {
                    const title = frameOf(element) || "Frame";
                    const picked = selectedIds.includes(element.id);
                    return (
                        <g key={element.id} className="canvas-el">
                            <rect className={picked ? "canvas-frame is-selected" : "canvas-frame"} x={element.at.x} y={element.at.y} width={element.at.width} height={element.at.height} rx={12} />
                            <g onPointerDown={(event) => pickElement(event, element.id)}>
                                <rect className="canvas-frame-head" x={element.at.x} y={element.at.y} width={element.at.width} height={34} rx={12} />
                                <text className="canvas-frame-title" x={element.at.x + 14} y={element.at.y + 23}>
                                    {linesOf(title, 58).slice(0, 1).join("") || "Frame"}
                                </text>
                            </g>
                        </g>
                    );
                })}
                {ink.map((element) => {
                    if (!("ink" in element.kind)) return null;
                    const points = element.kind.ink.points.map((point) => `${point.x},${point.y}`).join(" ");
                    if (!points) return null;
                    return <polyline key={element.id} className={selectedIds.includes(element.id) ? "canvas-ink is-selected" : "canvas-ink"} points={points} />;
                })}
                {connectors.map((element) => {
                    if (!("connector" in element.kind)) return null;
                    const from = byId.get(element.kind.connector.from);
                    const to = byId.get(element.kind.connector.to);
                    if (!from || !to) return null;
                    const start = edgeOf(from, centreOf(to));
                    const end = edgeOf(to, centreOf(from));
                    const picked = selectedIds.includes(element.id);
                    const words = element.kind.connector.text ?? "";
                    return (
                        <g key={element.id}>
                            <line className={picked ? "canvas-link is-selected" : "canvas-link"} x1={start.x} y1={start.y} x2={end.x} y2={end.y} markerEnd="url(#canvas-arrow)" />
                            <line className="canvas-link-hit" x1={start.x} y1={start.y} x2={end.x} y2={end.y} onPointerDown={(event) => pickOne(event, element.id)} />
                            {words && (
                                <text className="canvas-link-words" x={(start.x + end.x) / 2} y={(start.y + end.y) / 2 - 7} textAnchor="middle">
                                    {linesOf(words, 24).slice(0, 2).join(" ")}
                                </text>
                            )}
                        </g>
                    );
                })}
                {others.map((element) => {
                    const picked = selectedIds.includes(element.id);
                    const at = element.at;
                    if ("sticky" in element.kind) {
                        const words = element.kind.sticky.text;
                        const lines = linesOf(words, 24).slice(0, 6);
                        return (
                            <g key={element.id} className="canvas-el" onPointerDown={(event) => pickElement(event, element.id)}>
                                <rect className={picked ? "canvas-sticky is-selected" : "canvas-sticky"} x={at.x} y={at.y} width={at.width} height={at.height} rx={6} />
                                {words ? (
                                    <text className="canvas-words" x={at.x + 14} y={at.y + 27}>
                                        {lines.map((line, number) => (
                                            <tspan key={number} x={at.x + 14} dy={number === 0 ? 0 : 19}>{line || " "}</tspan>
                                        ))}
                                    </text>
                                ) : <text className="canvas-placeholder" x={at.x + 14} y={at.y + 27}>Sticky note</text>}
                            </g>
                        );
                    }
                    if ("text" in element.kind) {
                        const words = element.kind.text.text;
                        const lines = linesOf(words, 34).slice(0, 5);
                        return (
                            <g key={element.id} className="canvas-el" onPointerDown={(event) => pickElement(event, element.id)}>
                                <rect className={picked ? "canvas-text-box is-selected" : "canvas-text-box"} x={at.x} y={at.y} width={at.width} height={at.height} rx={4} />
                                {words ? (
                                    <text className="canvas-words" x={at.x + 6} y={at.y + 24}>
                                        {lines.map((line, number) => (
                                            <tspan key={number} x={at.x + 6} dy={number === 0 ? 0 : 20}>{line || " "}</tspan>
                                        ))}
                                    </text>
                                ) : <text className="canvas-placeholder" x={at.x + 6} y={at.y + 24}>Text</text>}
                            </g>
                        );
                    }
                    if ("shape" in element.kind) {
                        const shape = element.kind.shape.shape;
                        const words = element.kind.shape.text ?? "";
                        const cx = at.x + at.width / 2;
                        const cy = at.y + at.height / 2;
                        const lines = linesOf(words, 18).slice(0, 4);
                        const top = cy - ((lines.length - 1) * 9);
                        const outline = picked ? "canvas-shape is-selected" : "canvas-shape";
                        return (
                            <g key={element.id} className="canvas-el" onPointerDown={(event) => pickElement(event, element.id)}>
                                {shape === "ellipse" ? (
                                    <ellipse className={outline} cx={cx} cy={cy} rx={at.width / 2} ry={at.height / 2} />
                                ) : shape === "diamond" ? (
                                    <polygon className={outline} points={`${cx},${at.y} ${at.x + at.width},${cy} ${cx},${at.y + at.height} ${at.x},${cy}`} />
                                ) : (
                                    <rect className={outline} x={at.x} y={at.y} width={at.width} height={at.height} rx={8} />
                                )}
                                {words ? (
                                    <text className="canvas-words" x={cx} y={top} textAnchor="middle">
                                        {lines.map((line, number) => (
                                            <tspan key={number} x={cx} dy={number === 0 ? 0 : 18}>{line || " "}</tspan>
                                        ))}
                                    </text>
                                ) : <text className="canvas-placeholder" x={cx} y={cy + 5} textAnchor="middle">Shape</text>}
                            </g>
                        );
                    }
                    if ("card" in element.kind) {
                        const card = element.kind.card;
                        const lines = linesOf(card.key, 26).slice(0, 3);
                        return (
                            <g key={element.id} className="canvas-el" onPointerDown={(event) => pickElement(event, element.id)} onDoubleClick={() => onOpenCard?.(card.key)}>
                                <rect className={picked ? "canvas-card is-selected" : "canvas-card"} x={at.x} y={at.y} width={at.width} height={at.height} rx={8} />
                                <text className="canvas-card-label" x={at.x + 12} y={at.y + 20}>Card</text>
                                <text className="canvas-words" x={at.x + 12} y={at.y + 42}>
                                    {lines.map((line, number) => (
                                        <tspan key={number} x={at.x + 12} dy={number === 0 ? 0 : 18}>{line || " "}</tspan>
                                    ))}
                                </text>
                                {taskStates?.has(card.key) ? (
                                    <text className="canvas-card-label" x={at.x + 12} y={at.y + at.height - 10}>Task: {taskStates.get(card.key)}</text>
                                ) : (
                                    card.version !== undefined && <text className="canvas-card-label" x={at.x + 12} y={at.y + at.height - 10}>Version {card.version}</text>
                                )}
                            </g>
                        );
                    }
                    return null;
                })}
                {pins &&
                    [...pins].map(([id, count]) => {
                        const element = byId.get(id);
                        if (!element || count < 1) return null;
                        const x = element.at.x + element.at.width - 4;
                        const y = element.at.y + 4;
                        return (
                            <g key={"pin-" + id} className="canvas-pin" onPointerDown={(event) => { event.stopPropagation(); onPick(id); }}>
                                <circle cx={x} cy={y} r={13} />
                                <text x={x} y={y + 4} textAnchor="middle">{count}</text>
                            </g>
                        );
                    })}
            </g>
        </svg>
    );
}

/** What a screen reader says about an element in the outline. */
export const describe = (element: CanvasElement): string => `${kindName(element)}: ${previewOf(element)}`;
