//! Pages made from a canvas: the canvas side lists them and makes one, and the page shows where it came from,
//! its stale state, its approval, its tasks and the Create tasks action. It is an ordinary page; the plan is a view.

import { useState } from "react";

import type { Agents, Reviewed } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { AGENTS, TODAY, allOf, pageOf, reviewOf, touchedBy } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { nameOf, nameFrom, whyOf } from "../words.ts";

export type CanvasPageLink = {
    key: string;
    id?: string;
    version: number;
    title?: string;
    canvas_version: number;
    elements: string[];
    view: string;
    stale: boolean;
    approved?: { version: number; by: string; at?: string } | null;
    trashed?: boolean;
};
export type CanvasTaskLine = { key: string; version?: number; title?: string; stage?: string; is?: string; held_by?: string };
export type CanvasHandoff = {
    page: { id?: string; key: string; version: number };
    canvas: { key: string; version: number };
    elements: string[];
    view: string;
    stale: boolean;
    canvas_newest?: number;
    approved?: { version: number; by: string; at?: string } | null;
    tasks: CanvasTaskLine[];
};
export type CanvasReadExtra = { key: string; version: number; title?: string; pages?: CanvasPageLink[]; tasks?: CanvasTaskLine[] };

export const canvasQuestion = (key: string): string => "/v1/canvas?" + new URLSearchParams({ key }).toString();
const activityQuestion = (canvas: string): string => "/v1/canvas/activity?" + new URLSearchParams({ canvas }).toString();
const taskPath = (key: string): string => "/t/" + (key.startsWith("sys/tasks/") ? key.slice("sys/tasks/".length) : key);

const touchesFor = (page: string, version: number, canvas: string): string[] => [
    ...touchedBy(page),
    reviewOf(page),
    reviewOf(page, version),
    allOf(page, version),
    pageOf(page),
    TODAY,
    AGENTS,
    canvasQuestion(canvas),
    activityQuestion(canvas),
];

/** The pages that come from this canvas, and the way to make one. Only a person who may work makes one. */
export function PagesPanel({ canvas, version, selectedIds, speaks, canvasTitle }: { canvas: string; version: number; selectedIds: readonly string[]; speaks: boolean; canvasTitle?: string }) {
    const space = useSpace();
    const { say, tell } = useTelling();
    const { go, link } = useGoing();
    const { value: extra, why } = useAnswer<CanvasReadExtra>(canvasQuestion(canvas));
    const [title, setTitle] = useState((canvasTitle || "Canvas") + " plan");
    const [key, setKey] = useState("plans/" + nameFrom((canvasTitle || "Canvas") + " plan"));
    const [view, setView] = useState("plan");
    const [busy, setBusy] = useState(false);
    const touches = touchesFor(canvas, version, canvas);
    const create = async (): Promise<void> => {
        if (busy || !speaks || !key.trim() || !title.trim()) return;
        setBusy(true);
        try {
            const said = await space.act<{ page?: { key?: string } }>("/v1/do/canvas.page", { canvas: { key: canvas, version }, elements: [...selectedIds], page: { key: key.trim(), title: title.trim(), view } }, touches);
            const made = said?.page?.key;
            say({ says: "The page is made from this canvas, at the version that was read." });
            if (made) go("/w/" + made);
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(false);
        }
    };
    const pages = (extra?.pages ?? []).filter((one) => !one.trashed);
    return (
        <section className="canvas-panel" aria-label="Pages from this canvas">
            <h2>Pages from this canvas</h2>
            <p className="soft small">A page is an ordinary page. It pins this canvas at the version that was read, lists the element IDs, and says where it came from. A newer canvas makes it stale; updating it makes a new page version.</p>
            {why !== undefined && extra === undefined && <p role="alert">{whyOf(why)}</p>}
            {pages.length === 0 && <p className="soft">No page comes from this canvas yet.</p>}
            <ul className="canvas-pages">
                {pages.map((one) => (
                    <li key={one.key}>
                        <a {...link("/w/" + one.key + "?v=" + one.version)}>{one.title || one.key}</a>
                        <span className="soft small"> - {one.view}, canvas version {one.canvas_version}{one.stale ? ", stale" : ""}{one.approved ? ", approved" : ""}</span>
                    </li>
                ))}
            </ul>
            {speaks && (
                <form className="canvas-new-page" onSubmit={(event) => { event.preventDefault(); void create(); }}>
                    <h3>New page</h3>
                    <label className="canvas-field">
                        <span>Title</span>
                        <input maxLength={200} value={title} onChange={(event) => { setTitle(event.target.value); setKey("plans/" + nameFrom(event.target.value || "Canvas plan")); }} />
                    </label>
                    <label className="canvas-field">
                        <span>Page key</span>
                        <input maxLength={200} value={key} onChange={(event) => setKey(event.target.value)} />
                    </label>
                    <label className="canvas-field">
                        <span>What the page is for</span>
                        <select value={view} onChange={(event) => setView(event.target.value)}>
                            <option value="plan">Plan</option>
                            <option value="summary">Summary</option>
                            <option value="decision">Decision</option>
                            <option value="brief">Brief</option>
                            <option value="free">Free page</option>
                        </select>
                    </label>
                    <p className="soft small">{selectedIds.length === 0 ? "The whole canvas is pinned." : selectedIds.length + " selected element" + (selectedIds.length === 1 ? " is" : "s are") + " pinned."} Making a page never makes a task and never changes the canvas.</p>
                    <Button kind="main" isSubmit disabled={busy || !key.trim() || !title.trim()}>{busy ? "Making the page..." : "New page"}</Button>
                </form>
            )}
        </section>
    );
}

/** What a page that came from a canvas shows above its ordinary text: source, stale, approval, tasks and Create tasks. */
export function CanvasFromPanel({ review }: { review: Reviewed }) {
    const handoff = (review as Reviewed & { handoff?: CanvasHandoff }).handoff;
    if (!handoff || review.kind === "canvas") return null;
    return <CanvasFromBody review={review} handoff={handoff} />;
}

function CanvasFromBody({ review, handoff }: { review: Reviewed; handoff: CanvasHandoff }) {
    const space = useSpace();
    const { say, tell } = useTelling();
    const { link } = useGoing();
    const { value: agents } = useAnswer<Agents>(AGENTS);
    const mayWrite = space.me.role !== "read";
    const mayApprove = space.me.role === "approve" || space.me.role === "manage";
    const approved = handoff.approved !== undefined && handoff.approved !== null && handoff.approved.version === review.version;
    const newest = handoff.canvas_newest ?? handoff.canvas.version;
    const touches = touchesFor(review.key, review.version, handoff.canvas.key);
    const [busy, setBusy] = useState<string | undefined>();
    const [rows, setRows] = useState([{ title: "", goal: "", who: "" }]);
    const update = async (): Promise<void> => {
        if (busy) return;
        setBusy("update");
        try {
            await space.act("/v1/do/canvas.page_update", { page: { key: review.key, version: review.version }, canvas: { key: handoff.canvas.key, version: newest } }, touches);
            say({ says: "The page is updated to the newer canvas, as a new page version." });
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(undefined);
        }
    };
    const approve = async (): Promise<void> => {
        if (busy) return;
        setBusy("approve");
        try {
            await space.act("/v1/do/canvas.page_approve", { page: { key: review.key, version: review.version }, text: "", moved: [] }, touches);
            say({ says: "The page is approved." });
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(undefined);
        }
    };
    const createTasks = async (): Promise<void> => {
        if (busy) return;
        const wanted = rows.filter((one) => one.title.trim() && one.goal.trim());
        if (wanted.length === 0) return;
        setBusy("tasks");
        try {
            const tasks = wanted.map((one, at) => ({ name: "task-" + (at + 1), title: one.title.trim(), goal: one.goal.trim(), ...(one.who ? { for: one.who } : {}) }));
            await space.act("/v1/do/canvas.create_tasks", { page: { key: review.key, version: review.version }, tasks }, touches);
            setRows([{ title: "", goal: "", who: "" }]);
            say({ says: "The tasks are ordinary tasks, pinned to this page and to the canvas version." });
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(undefined);
        }
    };
    const isPlan = handoff.view === "plan";
    return (
        <section className="canvas-from" aria-label={isPlan ? "Plan" : "From the canvas"}>
            <p className="soft small">
                From the canvas{" "}
                <a {...link("/w/" + handoff.canvas.key + "?v=" + handoff.canvas.version)}>{handoff.canvas.key}</a>{" "}
                at version {handoff.canvas.version}. Elements used: {handoff.elements.length ? handoff.elements.join(", ") : "none"}.
            </p>
            {handoff.stale && (
                <p className="banner" role="alert">
                    <span>The canvas moved on to version {newest}. This page pins version {handoff.canvas.version} and still names it.</span>
                    {mayWrite && <Button kind="line" disabled={busy !== undefined} onClick={() => void update()}>{busy === "update" ? "Updating..." : "Update to version " + newest}</Button>}
                </p>
            )}
            <p>
                {approved ? (
                    <span className="soft small">Approved by {nameOf(handoff.approved?.by ?? "a person")}.</span>
                ) : mayApprove ? (
                    <Button kind="main" disabled={busy !== undefined} onClick={() => void approve()}>{busy === "approve" ? "Approving..." : "Approve page"}</Button>
                ) : (
                    <span className="soft small">Waits for a person who may approve.</span>
                )}
            </p>
            <h3>Tasks</h3>
            {handoff.tasks.length === 0 ? (
                <p className="soft small">No task comes from this page yet.</p>
            ) : (
                <ul className="canvas-tasks">
                    {handoff.tasks.map((one) => (
                        <li key={one.key}>
                            <a {...link(taskPath(one.key))}>{one.title ?? one.key}</a>{" "}
                            <span className="soft small">{one.stage ?? one.is ?? ""}{one.held_by ? " - " + nameOf(one.held_by) : ""}</span>
                        </li>
                    ))}
                </ul>
            )}
            {mayWrite && !approved && <p className="soft small">A person must approve this page before tasks can be created from it.</p>}
            {mayWrite && approved && (
                <form className="canvas-new-tasks" onSubmit={(event) => { event.preventDefault(); void createTasks(); }}>
                    <h3>Create tasks</h3>
                    {rows.map((row, at) => (
                        <div key={at} className="canvas-task-row">
                            <label className="canvas-field">
                                <span>Task title</span>
                                <input maxLength={200} value={row.title} onChange={(event) => setRows((now) => now.map((one, which) => (which === at ? { ...one, title: event.target.value } : one)))} />
                            </label>
                            <label className="canvas-field">
                                <span>What to do</span>
                                <textarea rows={2} maxLength={10000} value={row.goal} onChange={(event) => setRows((now) => now.map((one, which) => (which === at ? { ...one, goal: event.target.value } : one)))} />
                            </label>
                            <label className="canvas-field">
                                <span>For which agent (optional)</span>
                                <select value={row.who} onChange={(event) => setRows((now) => now.map((one, which) => (which === at ? { ...one, who: event.target.value } : one)))}>
                                    <option value="">Whoever fits</option>
                                    {(agents?.agents ?? []).filter((one) => one.stands !== "out").map((one) => <option key={one.agent} value={one.agent}>{nameOf(one.agent)}</option>)}
                                </select>
                            </label>
                        </div>
                    ))}
                    <p>
                        <Button kind="line" onClick={() => setRows((now) => [...now, { title: "", goal: "", who: "" }])}>Add another task</Button>{" "}
                        <Button kind="main" isSubmit disabled={busy !== undefined || rows.every((one) => !one.title.trim() || !one.goal.trim())}>{busy === "tasks" ? "Creating..." : "Create tasks"}</Button>
                    </p>
                </form>
            )}
        </section>
    );
}
