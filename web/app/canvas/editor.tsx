//! A canvas on the page of anything that is no page of text: read it, change it, and save a new version.

import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";

import type { Reviewed, Threads } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { isMoved } from "../deciding.tsx";
import { allOf, reviewOf, touchedBy } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { canvasThingAddress, mayEditCanvas, nativeEngine, saveCanvas, watchLeaving } from "./engine.ts";
import { PagesPanel, canvasQuestion, type CanvasReadExtra } from "./handoff.tsx";
import { EMPTY_HINT, fitView, frameAt, framesOf, kindName, previewOf, problem, textOf, type Canvas, type CanvasElement } from "./model.ts";
import { ActivityPanel, GiveWorkPanel, ProposalsPanel, ThreadsPanel, threadsQuestion } from "./panels.tsx";
import { PresentView } from "./present.tsx";
import { Surface, type Camera } from "./surface.tsx";
import "./canvas.css";

type Stored = {
    value?: {
        _artifact?: { title?: string; body?: { canvas?: Canvas }; [key: string]: unknown };
    };
};

type Notice = { tone: "error" | "conflict"; words: string };

const TOOLBAR = "Canvas tools";

/** A canvas as Thing shows it. It stays inside Decide, so comments and the yes stand below it. */
export function CanvasRead({ review, onDirty }: { review: Reviewed; onDirty: (dirty: boolean) => void }) {
    const canvas = review.canvas;
    if (!canvas) return <p role="alert">This version says it is a canvas, but no canvas came with it. Load the page again.</p>;
    return <CanvasEditor key={review.version} review={review} canvas={canvas} onDirty={onDirty} />;
}

const labelOf = (element: CanvasElement): string => {
    if ("frame" in element.kind) return "Frame title";
    if ("connector" in element.kind) return "Words on the line";
    if ("shape" in element.kind) return "Words in the shape";
    return "Words";
};

const detailOf = (element: CanvasElement): string | undefined => {
    if ("connector" in element.kind) return "It joins " + element.kind.connector.from + " and " + element.kind.connector.to + ".";
    if ("ink" in element.kind) return "A freehand line of " + element.kind.ink.points.length + " points.";
    if ("card" in element.kind) {
        const { key, version } = element.kind.card;
        return "It names " + key + (version === undefined ? "" : " at version " + version) + ".";
    }
    return undefined;
};

/** A tool in the board's floating pill: its sign is the button, and its name is the tooltip and what a screen reader says. */
function CanvasTool({ sign, name, onClick, isOn, disabled, isSave = false }: { sign: SignName; name: string; onClick: () => void; isOn?: boolean; disabled?: boolean; isSave?: boolean }) {
    return (
        <button type="button" className={`canvas-tool${isOn ? " is-on" : ""}${isSave ? " is-save" : ""}`} aria-label={name} title={name} aria-pressed={isOn} disabled={disabled} onClick={onClick}>
            <Sign name={sign} />
            {isSave && <span className="canvas-tool-label">{name}</span>}
        </button>
    );
}

function CanvasEditor({ review, canvas, onDirty }: { review: Reviewed; canvas: Canvas; onDirty: (dirty: boolean) => void }) {
    const space = useSpace();
    const { say } = useTelling();
    const { go } = useGoing();
    const { value: stored, why: whyStored } = useAnswer<Stored>(allOf(review.key, review.version));
    const { value: threads } = useAnswer<Threads>(threadsQuestion(review.key));
    const { value: extra } = useAnswer<CanvasReadExtra>(canvasQuestion(review.key));
    const artifact = stored?.value?._artifact;
    // An older version is only read. If a newer one came while this one is open, saving is still tried: the server
    // refuses it with the newer version, and nothing of the other person is overwritten.
    const mayEdit = mayEditCanvas(space.me.role, review.version, review.latest);
    const speaks = space.me.role !== "read";

    const [draft, setDraft] = useState<Canvas>(() => ({ format: canvas.format, elements: canvas.elements.map((element) => ({ ...element, at: { ...element.at }, kind: { ...element.kind } as CanvasElement["kind"] })) }));
    const [title, setTitle] = useState(review.title ?? "Untitled canvas");
    const [selectedIds, setSelectedIds] = useState<string[]>([]);
    const [camera, setCamera] = useState<Camera>(() => fitView(canvas));
    const [tool, setTool] = useState<"select" | "connect">("select");
    const [connectFrom, setConnectFrom] = useState<string>();
    const [notice, setNotice] = useState<Notice>();
    const [saving, setSaving] = useState(false);
    const [dirty, setDirty] = useState(false);
    const [focusWords, setFocusWords] = useState(0);
    const [presenting, setPresenting] = useState<string>();
    const [panel, setPanel] = useState<"threads" | "activity" | "proposals" | "pages" | "work">("threads");
    const textRef = useRef<HTMLTextAreaElement>(null);
    const saveNow = useRef<() => Promise<void>>(async () => undefined);
    const dirtyNow = useRef(false);

    const selected = useMemo(() => (selectedIds.length === 1 ? draft.elements.find((element) => element.id === selectedIds[0]) : undefined), [draft, selectedIds]);
    const selectedCard = selected && "card" in selected.kind ? selected.kind.card : undefined;
    const selectedFrame = selected && "frame" in selected.kind ? selected.id : undefined;
    const problemNow = useMemo(() => problem(draft), [draft]);
    const canSave = mayEdit && dirty && !saving && problemNow === undefined && artifact !== undefined;
    const isConnecting = tool === "connect";
    const frames = useMemo(() => framesOf(draft), [draft]);

    // Open comments drawn at the elements they speak about.
    const pins = useMemo(() => {
        const found = new Map<string, number>();
        for (const thread of threads?.threads ?? []) {
            const at = thread.at;
            if (at && "element" in at) found.set(at.element, (found.get(at.element) ?? 0) + 1);
        }
        return found;
    }, [threads]);
    const taskStates = useMemo(() => new Map((extra?.tasks ?? []).map((one) => [one.key, one.stage ?? one.is ?? "task"])), [extra]);

    // The words box takes the keyboard after a new element, so a person can type at once.
    useEffect(() => {
        if (focusWords === 0 || !mayEdit) return;
        textRef.current?.focus();
    }, [focusWords, mayEdit]);

    // The page around it needs to know when it must not swap this canvas for a newer version under the person's hands.
    useEffect(() => {
        onDirty(dirty);
        return () => onDirty(false);
    }, [dirty, onDirty]);

    const centre = (): { x: number; y: number } => ({ x: (500 - camera.x) / camera.zoom, y: (300 - camera.y) / camera.zoom });

    const cancelConnect = (): void => {
        setTool("select");
        setConnectFrom(undefined);
    };

    const addOne = (which: "sticky" | "text" | "shape" | "frame"): void => {
        if (!mayEdit) return;
        const point = centre();
        const wantedFrame = which === "frame" ? undefined : (selectedFrame ?? frameAt(draft, point));
        const size = which === "sticky" ? { width: 220, height: 120 } : which === "text" ? { width: 300, height: 72 } : which === "shape" ? { width: 180, height: 100 } : { width: 800, height: 560 };
        const spot = nativeEngine.spot(draft, wantedFrame, point, size.width, size.height);
        const frame = which === "frame" ? undefined : spot.frame;
        const made = which === "sticky" ? nativeEngine.addSticky(draft, spot.x, spot.y, frame) : which === "text" ? nativeEngine.addText(draft, spot.x, spot.y, frame) : which === "shape" ? nativeEngine.addShape(draft, spot.x, spot.y, "rectangle", frame) : nativeEngine.addFrame(draft, spot.x, spot.y, "Frame");
        setDraft(made.canvas);
        setDirty(true);
        setSelectedIds([made.id]);
        setNotice(undefined);
        cancelConnect();
        const placed = made.canvas.elements.find((element) => element.id === made.id);
        if (placed && (placed.at.x * camera.zoom + camera.x < 0 || placed.at.y * camera.zoom + camera.y < 0 || (placed.at.x + placed.at.width) * camera.zoom + camera.x > 1000 || (placed.at.y + placed.at.height) * camera.zoom + camera.y > 600)) setCamera(fitView(made.canvas));
        if (which !== "frame") setFocusWords((count) => count + 1);
    };

    const moveSelected = (id: string, dx: number, dy: number): void => {
        if (!mayEdit) return;
        const ids = selectedIds.includes(id) ? selectedIds : [id];
        setDraft((now) => nativeEngine.move(now, ids, dx, dy));
        setDirty(true);
        setNotice(undefined);
    };

    const panBy = (dx: number, dy: number): void => {
        setCamera((now) => ({ ...now, x: now.x + dx, y: now.y + dy }));
    };

    const zoomBy = (factor: number): void => {
        setCamera((now) => {
            const zoom = Math.min(3, Math.max(0.2, now.zoom * factor));
            return { zoom, x: 500 - ((500 - now.x) / now.zoom) * zoom, y: 300 - ((300 - now.y) / now.zoom) * zoom };
        });
    };

    const pick = (id: string | undefined, additive = false): void => {
        if (id === undefined) {
            cancelConnect();
            setSelectedIds([]);
            return;
        }
        if (!draft.elements.some((element) => element.id === id)) return;
        if (isConnecting) {
            if (connectFrom === undefined) {
                setConnectFrom(id);
                setSelectedIds([id]);
                return;
            }
            if (connectFrom === id) {
                setNotice({ tone: "error", words: "Pick a different element for the other end of the line." });
                return;
            }
            const made = nativeEngine.addConnector(draft, connectFrom, id);
            if (made.id) {
                setDraft(made.canvas);
                setDirty(true);
                setSelectedIds([made.id]);
                setNotice(undefined);
            } else setNotice({ tone: "error", words: "Those two are already joined, or one of them is gone." });
            cancelConnect();
            return;
        }
        if (additive) {
            setSelectedIds((now) => (now.includes(id) ? now.filter((one) => one !== id) : [...now, id]));
            return;
        }
        setSelectedIds((now) => (now.includes(id) ? now : [id]));
    };

    const changeText = (id: string, words: string): void => {
        if (!mayEdit) return;
        setDraft((now) => nativeEngine.setText(now, id, words));
        setDirty(true);
        setNotice(undefined);
    };

    const removeSelected = (): void => {
        if (!mayEdit || selectedIds.length === 0) return;
        setDraft((now) => selectedIds.reduce((all, id) => nativeEngine.remove(all, id), now));
        setDirty(true);
        setSelectedIds([]);
        setNotice(undefined);
        cancelConnect();
    };

    const groupSelected = (): void => {
        if (!mayEdit || selectedIds.length < 2) return;
        const made = nativeEngine.group(draft, selectedIds);
        if (!made.id) return;
        setDraft(made.canvas);
        setDirty(true);
        setSelectedIds([made.id]);
        setNotice(undefined);
    };

    const onKey = (event: KeyboardEvent<SVGSVGElement>): void => {
        if (event.key === "Escape") {
            cancelConnect();
            setSelectedIds([]);
            return;
        }
        if (event.key === "Delete" || event.key === "Backspace") {
            if (mayEdit && selectedIds.length > 0) {
                event.preventDefault();
                removeSelected();
            }
            return;
        }
        if (!mayEdit || selectedIds.length === 0) return;
        const step = event.shiftKey ? 1 : 10;
        let dx = 0;
        let dy = 0;
        if (event.key === "ArrowLeft") dx = -step;
        else if (event.key === "ArrowRight") dx = step;
        else if (event.key === "ArrowUp") dy = -step;
        else if (event.key === "ArrowDown") dy = step;
        if (dx !== 0 || dy !== 0) {
            event.preventDefault();
            setDraft((now) => nativeEngine.move(now, selectedIds, dx, dy));
            setDirty(true);
            setNotice(undefined);
        }
    };

    const save = async (): Promise<void> => {
        if (!artifact || !canSave || !mayEdit) return;
        setSaving(true);
        setNotice(undefined);
        const result = await saveCanvas(
            (path, body, touches) => space.act(path, body, touches),
            review,
            artifact,
            title,
            draft,
            [...touchedBy(review.key), reviewOf(review.key), reviewOf(review.key, review.version), allOf(review.key, review.version)],
            isMoved,
            whyOf,
        );
        if (result.ok) {
            setDirty(false);
            say({ says: "The canvas is saved." });
        } else setNotice(result.notice);
        setSaving(false);
    };
    saveNow.current = save;
    dirtyNow.current = dirty;

    // A pause in editing is a checkpoint: after the last move one version is written, never one for each move.
    useEffect(() => {
        if (!dirty || saving || !mayEdit || problemNow !== undefined || artifact === undefined) return;
        const timer = window.setTimeout(() => void saveNow.current(), 1_200);
        return () => window.clearTimeout(timer);
    }, [dirty, saving, mayEdit, problemNow, artifact, draft, title]);

    // Leaving the canvas is a checkpoint too. The request goes out at once; the server writes one version, or refuses it
    // when the canvas moved, and the notice says which.
    useEffect(() => {
        return watchLeaving(() => dirtyNow.current, () => void saveNow.current(), window, document);
    }, []);

    const status = saving ? "Saving..." : problemNow ? "This canvas cannot be saved: " + problemNow : dirty ? "Unsaved changes." : artifact ? "All changes are saved." : whyStored ? "What is stored did not come: " + whyOf(whyStored) : "Reading what is stored...";

    const tabs: { id: "threads" | "activity" | "proposals" | "pages" | "work"; label: string }[] = [
        { id: "threads", label: "Comments" },
        { id: "activity", label: "Activity" },
        { id: "proposals", label: "Proposals" },
        { id: "pages", label: "Pages" },
        ...(speaks ? [{ id: "work" as const, label: "Give work" }] : []),
    ];

    return (
        <>
            {presenting && frames.some((one) => one.id === presenting) && (
                <PresentView canvas={draft} frameId={presenting} onClose={() => setPresenting(undefined)} onOpenCard={(key) => go(canvasThingAddress(key))} />
            )}
            <div className="canvas-app">
                {mayEdit && (
                    <label className="canvas-title">
                        <span className="soft">Title</span>
                        <input aria-label="Canvas title" maxLength={200} value={title} onChange={(event) => { setTitle(event.target.value); setDirty(true); setNotice(undefined); }} />
                    </label>
                )}
                {!mayEdit && (
                    <p className="canvas-readonly soft small">Only the newest version can be changed, and only by someone who may write.</p>
                )}
                {isConnecting && (
                    <p className="canvas-hint" role="status">
                        {connectFrom === undefined ? "Pick the element the line starts at." : "Now pick the element the line ends at."}
                    </p>
                )}
                {draft.elements.length === 0 && <p className="canvas-empty soft">{EMPTY_HINT}</p>}
                {notice && (
                    <p className="banner" role="alert">
                        <span>{notice.words}</span>
                        {notice.tone === "conflict" && <Button kind="line" onClick={() => location.reload()}>Load the newer version</Button>}
                    </p>
                )}
                <div className="canvas-board-wrap">
                    <Surface
                        canvas={draft}
                        camera={camera}
                        selectedIds={selectedIds}
                        pins={pins}
                        taskStates={taskStates}
                        isConnecting={isConnecting}
                        readOnly={!mayEdit}
                        onPick={pick}
                        onMove={moveSelected}
                        onPan={panBy}
                        onKey={onKey}
                        onOpenCard={(key) => go(canvasThingAddress(key))}
                    />
                    <span className="canvas-zoom" role="group" aria-label="Zoom">
                        <Button kind="quiet" aria-label="Zoom out" title="Zoom out" onClick={() => zoomBy(1 / 1.2)}>-</Button>
                        <span aria-live="polite">{Math.round(camera.zoom * 100)}%</span>
                        <Button kind="quiet" aria-label="Zoom in" title="Zoom in" onClick={() => zoomBy(1.2)}>+</Button>
                        <Button kind="quiet" onClick={() => setCamera(fitView(draft))}>Fit</Button>
                    </span>
                    {(mayEdit || frames.length > 0) && (
                        <div className="canvas-board-tools" role="toolbar" aria-label={TOOLBAR}>
                            {mayEdit ? (
                                <>
                                    <CanvasTool sign="select" name="Select" isOn={tool === "select"} onClick={cancelConnect} />
                                    <CanvasTool sign="sticky" name="Add sticky" onClick={() => addOne("sticky")} />
                                    <CanvasTool sign="text" name="Add text" onClick={() => addOne("text")} />
                                    <CanvasTool sign="shape" name="Add shape" onClick={() => addOne("shape")} />
                                    <CanvasTool sign="frame" name="Add frame" onClick={() => addOne("frame")} />
                                    <CanvasTool sign="link" name={isConnecting ? "Cancel line" : "Connect two"} isOn={isConnecting} onClick={() => { setNotice(undefined); if (isConnecting) cancelConnect(); else setTool("connect"); }} />
                                    <span className="canvas-tool-sep" aria-hidden="true" />
                                    <CanvasTool sign="group" name="Group in frame" disabled={selectedIds.length < 2} onClick={groupSelected} />
                                    <CanvasTool sign="trash" name="Delete" disabled={selectedIds.length === 0} onClick={removeSelected} />
                                    {frames.length > 0 && (
                                        <>
                                            <span className="canvas-tool-sep" aria-hidden="true" />
                                            <CanvasTool sign="screen" name="Present" onClick={() => setPresenting(selectedFrame ?? frames[0]!.id)} />
                                        </>
                                    )}
                                    <span className="canvas-tool-sep" aria-hidden="true" />
                                    <CanvasTool sign="save" name={saving ? "Saving..." : "Save canvas"} disabled={!canSave} isSave onClick={() => void save()} />
                                </>
                            ) : (
                                <CanvasTool sign="screen" name="Present" onClick={() => setPresenting(selectedFrame ?? frames[0]!.id)} />
                            )}
                        </div>
                    )}
                </div>
                <p className="canvas-status soft small" role="status">{status}</p>
                <div className="canvas-panels">
                    <section className="canvas-panel" aria-label="Selected element">
                        <h2>{selectedIds.length > 1 ? selectedIds.length + " elements selected" : "Selected element"}</h2>
                        {selectedIds.length === 0 ? (
                            <p className="soft">Pick an element on the canvas, or in the outline below. Use Shift and click to select several, then move or group them together.</p>
                        ) : selectedIds.length > 1 ? (
                            <>
                                <p className="soft">They move together when you drag any of them or use the arrow keys.</p>
                                {mayEdit && (
                                    <p>
                                        <Button kind="line" onClick={groupSelected}>Group in frame</Button>{" "}
                                        <Button kind="line" onClick={removeSelected}>Delete</Button>
                                    </p>
                                )}
                            </>
                        ) : selected ? (
                            <>
                                <p className="soft"><b>{kindName(selected)}</b> - id <code>{selected.id}</code>{selected.frame ? " in frame " + selected.frame : ""}</p>
                                {textOf(selected) !== undefined ? (
                                    mayEdit ? (
                                        <label className="canvas-field">
                                            <span>{labelOf(selected)}</span>
                                            <textarea ref={textRef} rows={4} maxLength={10000} value={textOf(selected) ?? ""} onChange={(event) => changeText(selected.id, event.target.value)} />
                                        </label>
                                    ) : (
                                        <p className="canvas-words-html">{textOf(selected) || <span className="soft">No words.</span>}</p>
                                    )
                                ) : (
                                    <p className="soft">{detailOf(selected)}</p>
                                )}
                                {selectedCard && (
                                    <p><button type="button" className="lk" onClick={() => go(canvasThingAddress(selectedCard.key))}>Open {selectedCard.key}</button></p>
                                )}
                                {selectedFrame && mayEdit && <p className="soft small">New stickies, text and shapes go into this frame while it is selected. Present shows its frames.</p>}
                                {mayEdit && <p><Button kind="line" onClick={removeSelected}>Remove</Button></p>}
                            </>
                        ) : null}
                    </section>
                    <section className="canvas-panel" aria-label="Outline">
                        <h2>Outline</h2>
                        {draft.elements.length === 0 ? (
                            <p className="soft">No elements yet.</p>
                        ) : (
                            <ol className="canvas-outline">
                                {draft.elements.map((element) => (
                                    <li key={element.id}>
                                        <button type="button" aria-pressed={selectedIds.includes(element.id)} className={selectedIds.includes(element.id) ? "is-selected" : undefined} onClick={(event) => pick(element.id, event.shiftKey)}>
                                            <span className="soft">{kindName(element)}{element.frame ? " in " + element.frame : ""}</span> {previewOf(element)}
                                        </button>
                                    </li>
                                ))}
                            </ol>
                        )}
                    </section>
                </div>
                <div className="canvas-side">
                    <div className="canvas-tabs" role="tablist" aria-label="Canvas panels">
                        {tabs.map((one) => (
                            <button key={one.id} type="button" role="tab" aria-selected={panel === one.id} className={panel === one.id ? "canvas-tab is-on" : "canvas-tab"} onClick={() => setPanel(one.id)}>
                                {one.label}
                            </button>
                        ))}
                    </div>
                    {panel === "threads" && <ThreadsPanel page={review.key} version={review.version} speaks={speaks} selected={selectedIds.length === 1 ? selectedIds[0] : undefined} onPick={(id) => pick(id)} />}
                    {panel === "activity" && <ActivityPanel page={review.key} />}
                    {panel === "proposals" && <ProposalsPanel page={review.key} version={review.version} onAccepted={() => { if (!dirty) onDirty(false); }} />}
                    {panel === "pages" && <PagesPanel canvas={review.key} version={review.version} selectedIds={selectedIds} speaks={speaks} canvasTitle={title} />}
                    {panel === "work" && speaks && <GiveWorkPanel page={review.key} version={review.version} selectedIds={selectedIds} />}
                </div>
            </div>
        </>
    );
}
